if exists( select * from sysobjects where id = object_id('uspD406_ComputeData_AssetData')  )
  drop procedure uspD406_ComputeData_AssetData
GO
create procedure uspD406_ComputeData_AssetData
 @ReportId int, 
 @ReportSiteId int, 
 @StartDate datetime, 
 @EndDate datetime,
 @AccSystemId int,  
 @SiteId int,  
 @IncludeChildSites int
as
begin

delete D406_Asset where ReportId = @ReportId and ReportSiteId = @ReportSiteId
delete D406_AssetValuation where ReportId = @ReportId and ReportSiteId = @ReportSiteId
delete D406_AssetTransactionDetail where ReportId = @ReportId and ReportSiteId = @ReportSiteId

declare @DepreciationSystemId int
select @DepreciationSystemId = AssetDepreciationSystemId from AssetDepreciationSystemXAccSystem (nolock)
where AccSystemId = @AccSystemId

declare @SAFTNOPropertyId int
select @SAFTNOPropertyId = PropertyId from Property (nolock) where PropertyCode =  'SAFT_NO'

declare @ExclChangePropertyId int
select @ExclChangePropertyId = PropertyId from Property (nolock) where PropertyCode =  'ASSET_EXCL'
             
CREATE TABLE #Asset(
AssetCardId int, SiteId int, InventoryNo varchar(100), ItemId int, FixAssetAccountId int, DepreciationAccountId int, 
AssetDescription varchar(512) collate database_default, AquisitionValue ChAmount,
InitialAssetValue ChAmount, FinalAssetValue ChAmount,
PartnerId int, PurchaseOrderDate datetime, DateOfAcquisition datetime, StartUpDate datetime, 
ExtraordinaryDepreciationMethod varchar(200), ExtraordinaryDepreciationAmountForPeriod numeric(18,2), 
MaxChangeStartingDate datetime, FirstChangeStartingDate datetime, 
InitialAssetStateCode varchar(50), FinalAssetStateCode varchar(50), 
AssetClass varchar(300), AssetGroup varchar(300),
AssetHistoryIdAtDate int, AssetHistorySiteIdAtDate int, AssetHistoryIdCrt int, AssetHistorySiteIdCrt int,
AssetHistoryIdBegin int, AssetHistorySiteIdBegin int, InventoryObject int, PIF_DocumentId int, PIF_SiteId int)

CREATE TABLE #AssetValuation(		
		AssetCardId int, AssetCardSiteId int, 		
		AssetValuationType varchar(100), ValuationClass varchar(250), 
		AcquisitionAndProductionCostsBegin numeric(18,2), AcquisitionAndProductionCostsEnd numeric(18,2),
		InvestmentSupport numeric(18,2), AssetLifeYear int, AssetLifeMonth int, 		
		AssetAddition numeric(18,2), 
		Transfers numeric(18,2), AssetDisposal numeric(18,2), 
		BookValueBegin numeric(18,2),
		DepreciationMethod varchar(250), DepreciationPercentage numeric(18,4), 
		DepreciationPrevPeriod numeric(18,2), DepreciationForPeriod numeric(18,2), AppreciationForPeriod numeric(18,2), 
		AccumulatedDepreciation numeric(18,2), 
		BookValueEnd numeric(18,2), 
		ExtraordinaryDepreciationMethod varchar(200), ExtraordinaryDepreciationAmountForPeriod numeric(18,2))

CREATE TABLE #AssetTransactionDetail (
DocumentId int,
DocumentDetailId int,
DocumentSiteId int,
AssetCardId int, 
AssetCardSiteId int, 
AssetTransactionType varchar(20),
Description varchar(250),
AssetTransactionDate datetime,
SupplierId int,
SupplierName varchar(250),
TransactionID varchar(200),

AVAssetValuationType varchar(100),
AVAcquisitionAndProductionCostsOnTransaction numeric(18,2),  --SD.AT.16
AVBookValueOnTransaction numeric(18,2), --SD.AT.17
AVAssetTransactionAmount numeric(18,2)) --SD.AT.18
                  
--insert starea finala 
--luam orice mijloc fix exista cu data achizitiei anterioara sfarsitului perioadei
insert into  #Asset(AssetCardId, SiteId, InventoryNo, ItemId, FixAssetAccountId, DepreciationAccountId, 
 AssetDescription, AquisitionValue, 
 PartnerId, PurchaseOrderDate, DateOfAcquisition, StartUpDate, 
 ExtraordinaryDepreciationMethod, ExtraordinaryDepreciationAmountForPeriod, 
 MaxChangeStartingDate, FirstChangeStartingDate,
 FinalAssetStateCode,AssetHistoryIdCrt, AssetHistorySiteIdCrt, InventoryObject,
 PIF_DocumentId, PIF_SiteId)
select               
 a.AssetCardId, a.SiteId, a.InventoryNo, a.ItemId, null as FixAssetAccountId, null as DepreciationAccountId, 
 itm.ItemName, null as AquisitionValue,
 null as PartnerId, null as PurchaseOrderDate, 
 --a.ReceptionDate as DateOfAcquisition,
 IsNull(dm.DocumentDate, a.ReceptionDate) as DateOfAcquisition,
 max(amd.ModifyDate) as StartUpDate,
 --max(dpif.DocumentDate) as StartUpDate, --sunt situatii cand procesul verbal se face cu o data si modificarea se aplica cu alta luna 
 --vezi de unde vinde datapif din fisa mijlocului fix
 '0' as ExtraordinaryDepreciationMethod, '0' as ExtraordinaryDepreciationAmountForPeriod, 
 MAX(case when scddh.DocumentDate <= @EndDate then ah.ChangeStartingDate else null end) as MaxChangeStartingDate,
 MAX(case when scddh.DocumentDate < @StartDate then ah.ChangeStartingDate else null end) as FirstChangeStartingDate,
 null as AssetStateCode, 
 a.CurrentAssetHistoryId, a.CurrentAssetHistorySiteId, 
 min(case when scddh.DocumentDate <= @EndDate then ah.InventoryObject else 1 end) InventoryObject,
 dpif.DocumentId, dpif.SiteId
from AssetCard a (nolock)  
inner join Document d (nolock) on a.AssetCardId = d.DocumentId and a.SiteId = d.SiteId and d.DocumentStateId = 36 and d.DocumentTypeId = 8001
left join DocumentProperty dp (nolock) on dp.DocumentId = d.DocumentId and dp.SiteId = d.SiteId and dp.PropertyId = @SAFTNOPropertyId and lower(PropertyValue) in ('da', '1')
left join (BusinessTransaction bta (nolock) 
		inner join TransactionTypeProperty ttp (nolock) on ttp.TransactionTypeId = bta.TransactionTypeId and ttp.PropertyId = @SAFTNOPropertyId and lower(PropertyValue) in ('da', '1'))
		on bta.DestDocId = d.DocumentId and bta.SiteId = d.SiteId
inner join Item itm (nolock) on itm.ItemId = a.ItemId  
inner join #Site s on s.SiteId=a.SiteId    
left join (AssetCardDetail acd (nolock)  
inner join Document dm (nolock) on dm.DocumentId = acd.OperationDocumentId and dm.SiteId = acd.OperationSiteId 
			and dm.DocumentStateId = 36 and dm.DocumentDate <= @EndDate 
			and dm.DocumentTypeId in (3003, 3014, 3001, 8015, 3202, 10002, 3016))
			on acd.AssetCardId = a.AssetCardId and acd.AssetCardSiteId = a.SiteId
inner join 
(AssetHistory ah (nolock)
left join AssetCardDetail acdh (nolock) on acdh.AssetHistoryId = ah.AssetHistoryId and acdh.SiteId = ah.SiteId
left join Document scddh (nolock) on scddh.DocumentId = acdh.OperationDocumentId and scddh.SiteId = acdh.OperationSiteId and scddh.DocumentStateId = 36)
--left join AssetMinutesDetail amdh (nolock) on amdh.AssetHistoryId = ah.AssetHistoryId and amdh.SiteId = ah.SiteId)
 on ah.AssetCardId = a.AssetCardId and ah.AssetCardSiteId = a.SiteId
left join (AssetCardDetail pif (nolock) 
			inner join Document dpif (nolock) on dpif.DocumentId = pif.OperationDocumentId and dpif.SiteId = pif.OperationSiteId 
				and dpif.DocumentStateId = 36 and dpif.DocumentTypeId = 8006
			inner join AssetMinutesDetail amd (nolock) on amd.AssetHistoryId = pif.AssetHistoryId and amd.SiteId = pif.SiteId
			and amd.ModifyDate <= @EndDate)
			on pif.AssetCardId = a.AssetCardId and pif.AssetCardSiteId = a.SiteId 

--where dpif.DocumentDate <= @EndDate --luam doar mijloacele fixe cu PV PIF anterior datei de sfarsit a raportarii
--vom lua toate mijloacele fixe existente la data 
--(data achizitiei sau recetiei mai mici decat sfarsitul perioadei)
where 
--a.ReceptionDate <= @EndDate
 IsNull(dm.DocumentDate, a.ReceptionDate) <= @EndDate
 and ttp.TransactionTypeId is null and dp.PropertyId is null 
group by a.AssetCardId, a.SiteId, a.InventoryNo, a.ItemId, itm.ItemName, 
		 a.CurrentAssetHistoryId, a.CurrentAssetHistorySiteId, a.ReceptionDate, dm.DocumentDate, dpif.DocumentId, dpif.SiteId
having  IsNull(max(case when scddh.DocumentDate < @StartDate then ah.InventoryObject else 0 end),0) = 0

--de pus un param de initializare, daca aducem sau nu mijloace fixe achizitionate 
--la sfarsitul perioadei, de modificat standardul
--delete a from #Asset a where a.StartUpDate is null

update a
set 
	a.AssetHistoryIdAtDate = b.MaxAssetHistoryId,
	a.AssetHistorySiteIdAtDate = b.MaxAssetHistorySiteId
from #Asset a 
inner join 
	(select a.AssetCardId, a.SiteId, max(ah.AssetHistoryId) as MaxAssetHistoryId, max(ah.SiteId) as MaxAssetHistorySiteId
	 from #Asset a 
	 inner join AssetHistory ah (nolock) on ah.AssetCardId = a.AssetCardId and ah.AssetCardSiteId = a.SiteId and 
							ah.ChangeStartingDate = a.MaxChangeStartingDate
	 join AssetCardDetail acd (nolock) on acd.AssetHistoryId = ah.AssetHistoryId and acd.SiteId = ah.SiteId
	 join Document d (nolock) on d.DocumentId = acd.OperationDocumentId and d.SiteId = acd.OperationSiteId and d.DocumentStateId = 36
	 group by a.AssetCardId, a.SiteId) b 
							on a.AssetCardId = b.AssetCardId and a.SiteId = b.SiteId


update a 
set
	FinalAssetStateCode = di.DictionaryItemCode,
	FinalAssetValue = ahd.AssetValue,	
	AssetClass = ac.AssetClassCode,
	AssetGroup = ag.AssetGroupCode
from #Asset a
inner join AssetHistory ah (nolock) on ah.AssetCardId = a.AssetCardId and ah.AssetCardSiteId = a.SiteId and 
				ah.AssetHistoryId = a.AssetHistoryIdAtDate and ah.SiteId = a.AssetHistorySiteIdAtDate
inner join AssetHistoryDetail ahd (nolock) on ahd.AssetHistoryId = ah.AssetHistoryId and ahd.SiteId = ah.SiteId and ahd.AccSystemId = @DepreciationSystemId
inner join DictionaryItem di (nolock) on di.DictionaryItemId = ah.AssetStateId
left join AssetCardXAccSystem x (nolock) on x.AssetCardId = a.AssetCardId and x.SiteId = a.SiteId and x.AccSystemId = @DepreciationSystemId
left join AssetClass ac (nolock) on ac.AssetClassId = IsNull(ahd.AssetClassId, x.AssetClassId)
left join AssetGroup ag (nolock) on ag.AssetGroupId = IsNull(ahd.AssetGroupId, x.AssetGroupId)

update a
set 
	a.AssetHistoryIdBegin = b.MaxAssetHistoryId,
	a.AssetHistorySiteIdBegin = b.MaxAssetHistorySiteId
from #Asset a 
inner join 
	(select a.AssetCardId, a.SiteId, max(ah.AssetHistoryId) as MaxAssetHistoryId, max(ah.SiteId) as MaxAssetHistorySiteId
	 from #Asset a 
	 inner join AssetHistory ah (nolock) on ah.AssetCardId = a.AssetCardId and ah.AssetCardSiteId = a.SiteId and 
							ah.ChangeStartingDate = a.FirstChangeStartingDate
	 join AssetCardDetail acd (nolock) on acd.AssetHistoryId = ah.AssetHistoryId and acd.SiteId = ah.SiteId
	 join Document d (nolock) on d.DocumentId = acd.OperationDocumentId and d.SiteId = acd.OperationSiteId and d.DocumentStateId = 36
	 --where d.DocumentDate < @StartDate
	 group by a.AssetCardId, a.SiteId) b 
							on a.AssetCardId = b.AssetCardId and a.SiteId = b.SiteId

update a
set 	
	InitialAssetStateCode = di.DictionaryItemCode,
	InitialAssetValue = ahd.AssetValue, --case when di.DictionaryItemCode = 'ASINACTIV' then 0 else ahd.AssetValue end,
	InventoryObject = isnull(ah.InventoryObject, 0)
from #Asset a 
inner join AssetHistory ah (nolock) on ah.AssetCardId = a.AssetCardId and ah.AssetCardSiteId = a.SiteId and 
			ah.AssetHistoryId = a.AssetHistoryIdBegin and ah.SiteId = a.AssetHistorySiteIdBegin
inner join AssetHistoryDetail ahd (nolock) on ahd.AssetHistoryId = ah.AssetHistoryId and ahd.SiteId = ah.SiteId and ahd.AccSystemId = @DepreciationSystemId
inner join DictionaryItem di (nolock) on di.DictionaryItemId = ah.AssetStateId

delete #Asset where InventoryObject = 1

update I      
 set FixAssetAccountId=AC.AccountId      
 from #Asset I      
      inner join Item it (nolock) on I.ItemId=it.ItemId      
      inner join ItemTypeXAccountChart IA  (nolock) on it.ItemTypeId = IA.ItemTypeId        
      inner join AccountChart AC (nolock) on IA.AccountId = AC.AccountId          
      inner join AccountingSystem ACS  (nolock) on AC.AccSystemId = ACS.AccSystemId        
      inner join DictionaryItem DI  (nolock) on IA.ItemAccountTypeId = DI.DictionaryItemId                
  where (DI.DictionaryItemCode = 'MF' or DI.DictionaryItemName = 'Mijloc fix') and ACS.AccSystemId=@AccSystemId  

update I      
 set FixAssetAccountId=AC.AccountId      
 from #Asset I      
      inner join ItemAccount IA  (nolock) on I.ItemId = IA.ItemId        
      inner join AccountChart AC  (nolock) on IA.AccountId = AC.AccountId          
      inner join AccountingSystem ACS  (nolock) on AC.AccSystemId = ACS.AccSystemId        
      inner join DictionaryItem DI  (nolock) on IA.ItemAccountTypeId = DI.DictionaryItemId                
where (DI.DictionaryItemCode = 'MF' or DI.DictionaryItemName = 'Mijloc fix') and ACS.AccSystemId=@AccSystemId   
          
 update I      
 set DepreciationAccountId=AC.AccountId      
 from #Asset I      
      inner join ItemAccount IA  (nolock) on I.ItemId = IA.ItemId        
      inner join AccountChart AC  (nolock) on IA.AccountId = AC.AccountId          
      inner join AccountingSystem ACS  (nolock) on AC.AccSystemId = ACS.AccSystemId        
      inner join DictionaryItem DI  (nolock) on IA.ItemAccountTypeId = DI.DictionaryItemId                
  where lower(DI.DictionaryItemName) = 'cont amortizare' and ACS.AccSystemId=@AccSystemId      
    
 update I      
 set DepreciationAccountId=AC.AccountId      
 from #Asset I      
      inner join Item it (nolock) on I.ItemId=it.ItemId      
      inner join ItemTypeXAccountChart IA  (nolock) on it.ItemTypeId = IA.ItemTypeId         
      inner join AccountChart AC  (nolock) on IA.AccountId = AC.AccountId          
      inner join AccountingSystem ACS (nolock) on AC.AccSystemId = ACS.AccSystemId        
      inner join DictionaryItem DI  (nolock) on IA.ItemAccountTypeId = DI.DictionaryItemId                
  where lower(DI.DictionaryItemName) = 'cont amortizare'  and ACS.AccSystemId=@AccSystemId      
        

update a
set 
	DateOfAcquisition = coalesce(a.DateOfAcquisition, dacdp.DocumentDate, a.StartUpDate),
	PartnerId = coalesce(i.PartnerId, g.SupplierId, r.PartnerId, ldn.PartnerId, cs.SupplierId),
	AquisitionValue = IsNull(ahd.AssetValue, 0)
from #Asset a
--3003	Nota de intrare - receptie, 3014	Factura import, 3001	Factura de aprovizionare, 8015	Proces verbal de receptie mijloace fixe
left join (AssetCardDetail acdp (nolock)
inner join Document dacdp (nolock) on dacdp.DocumentId = acdp.OperationDocumentId and dacdp.SiteId = acdp.OperationSiteId
										and dacdp.DocumentStateId = 36 and dacdp.DocumentTypeId in (3003, 3014, 3001, 8015, 3202, 10002, 3016)
inner join AssetHistoryDetail ahd on ahd.AssetHistoryId = acdp.AssetHistoryId and ahd.SiteId = acdp.SiteId and ahd.AccSystemId = @DepreciationSystemId
left join Invoice i (nolock) on dacdp.DocumentTypeId in (3014, 3001, 3202) and i.InvoiceId = dacdp.DocumentId and i.SiteId = dacdp.SiteId
left join GoodsReceivedNote g (nolock) on dacdp.DocumentTypeId in (3003) and  g.GoodsReceivedNoteId = dacdp.DocumentId and g.SiteId = dacdp.SiteId
left join AssetReceptionNote r (nolock) on dacdp.DocumentTypeId in (8015) and  r.AssetReceptionNoteId = dacdp.DocumentId and r.SiteId = dacdp.SiteId
left join LeasingDeliveryNote ldn (nolock) on dacdp.DocumentTypeId in (10002) and ldn.DocumentId =acdp.OperationDocumentId and ldn.SiteId=dacdp.SiteId      
left join CustomStatement cs (nolock) on dacdp.DocumentTypeId in (3016) and cs.CustomStatementId =acdp.OperationDocumentId and cs.SiteId=dacdp.SiteId ) 
										on acdp.AssetCardId = a.AssetCardId and acdp.AssetCardSiteId = a.SiteId
option (force order)


delete #Asset where AssetClass is null

CREATE TABLE #AssetChanges
		(	
			DocumentId int, SiteId int, AssetCardId int, AssetCardSiteId int, 
			AssetHistoryId int, AssetHistorySiteId int, 
			AssetStateId int, AssetStateCode varchar(255),
			DocumentDate datetime, ChangeStartingDate datetime, ModifyDate datetime, ChangeNo int, 
			AssetLifeTime int, DocumentTypeId int,
			InitialAssetValue ChAmount, FinalAssetValue ChAmount, 
			DiffDepreciationValue ChAmount, AssetValueChange ChAmount,
			Transition varchar(255), IsAnualReeval int, --0 nu e reevaluare, 1 e reevaluare anuala, 2 e reevaluare prin modernizare
			SalesValue numeric(18,2)
		)

insert into #AssetChanges(DocumentId, SiteId, AssetCardId, AssetCardSiteId, 
							AssetHistoryId, AssetHistorySiteId, 
							AssetStateId, AssetStateCode,
							DocumentDate, ChangeStartingDate, ModifyDate, ChangeNo, AssetLifeTime, 
							DocumentTypeId,
							InitialAssetValue, FinalAssetValue, DiffDepreciationValue, 
							AssetValueChange, IsAnualReeval)
select 
	d.DocumentId, d.SiteId, a.AssetCardId, a.SiteId, 
	ah.AssetHistoryId, ah.SiteId, ah.AssetStateId, di.DictionaryItemCode as AssetStateCode,
	d.DocumentDate, ah.ChangeStartingDate, ah.ModifyDate,
	ROW_NUMBER() OVER(PARTITION BY ah.AssetCardId, ah.AssetCardSiteId ORDER BY ah.ModifyDate, ah.AssetHistoryId, d.DocumentDate) as ChangeNo,
	ahd.LifeTime, d.DocumentTypeId,
	null as InitialAssetValue, ahd.AssetValue as FinalAssetValue,
	IsNull(x.DiffDepreciationValue,0), null as AssetValueChange,
	case 
		when d.DocumentTypeId not in (8002, 8003) then 0 
		when direev.DictionaryItemCode like '%REEV%' then 1
		else 2 
	end as IsAnualReeval
from #Asset a
inner join AssetHistory ah (nolock) on a.AssetCardId = ah.AssetCardId and a.SiteId = ah.AssetCardSiteId
inner join AssetHistoryDetail ahd (nolock) on ahd.AssetHistoryId = ah.AssetHistoryId and ahd.SiteId = ah.SiteId and ahd.AccSystemId = @DepreciationSystemId
left join AssetMinutesDetail amd (nolock) on amd.AssetHistoryId = ah.AssetHistoryId and amd.SiteId = ah.SiteId
left join AssetMinutesDetailXAccSystem x (nolock) on x.AssetMinutesDetailId = amd.AssetMinutesDetailId and x.SiteId = amd.SiteId and x.AccSystemId = @DepreciationSystemId
left join DictionaryItem di (nolock) on di.DictionaryItemId = ah.AssetStateId
left join DictionaryItem direev (nolock) on direev.DictionaryItemId = amd.AssetChangeReasonId
inner join AssetCardDetail acd (nolock) on acd.AssetHistoryId = ah.AssetHistoryId and acd.SiteId = ah.SiteId
inner join Document d (nolock) on d.DocumentId = acd.OperationDocumentId and d.SiteId = acd.OperationSiteId and d.DocumentStateId = 36
left join DocumentProperty dp (nolock) on dp.DocumentId = d.DocumentId and dp.SiteId = d.SiteId and dp.PropertyId = @SAFTNOPropertyId and lower(PropertyValue) in ('da', '1')
left join (BusinessTransaction bta (nolock) 
		inner join TransactionTypeProperty ttp (nolock) on ttp.TransactionTypeId = bta.TransactionTypeId and ttp.PropertyId = @SAFTNOPropertyId and lower(PropertyValue) in ('da', '1'))
		on bta.DestDocId = d.DocumentId and bta.SiteId = d.SiteId
where d.DocumentTypeId not in (8016) and dp.DocumentId is null and ttp.TransactionTypeId is null


if exists(select 1 from sysobjects so (nolock) 
	inner join syscolumns sc (nolock) on so.id = sc.id
	where so.name = 'AssetHistory' and sc.name = 'IsAnnualReevaluation')
begin
declare @SQL varchar(max)
set @SQL = '
update a
set IsAnualReeval = 1
from #AssetChanges a
inner join AssetHistory ah (nolock) on a.AssetHistoryId = ah.AssetHistoryId and a.SiteId = ah.SiteId
where ah.IsAnnualReevaluation = 1'
exec(@SQL)
end


update c
set 
	InitialAssetValue = IsNull(p.FinalAssetValue, c.FinalAssetValue),
	AssetValueChange = c.FinalAssetValue - IsNull(p.FinalAssetValue, c.FinalAssetValue), --- c.DiffDepreciationValue,
	Transition = 
		case 
			when p.AssetStateCode = 'ASCONS' and c.AssetStateCode = 'ASACTIV' then null
			when p.AssetStateCode <> c.AssetStateCode then c.AssetStateCode 
			when p.AssetCardId is null and c.AssetStateCode = 'ASINACTIV' then 'ASACHIZ'
			else null
		end
from #AssetChanges c
left join #AssetChanges p on c.AssetCardId = p.AssetCardId and c.AssetCardSiteId = p.AssetCardSiteId and c.ChangeNo - 1 = p.ChangeNo

update b
set SalesValue = IsNull(ide.Amount, b.FinalAssetValue)
from #AssetChanges b 
inner join AssetCardDetail acd on acd.AssetHistoryId = b.AssetHistoryId and acd.SiteId = b.AssetHistorySiteId
left join InvoiceDetail ide (nolock) on ide.InvoiceDetailId = acd.OperationDocDetailId and ide.SiteId = acd.OperationSiteId
where b.DocumentDate between @StartDate and @EndDate  and  b.Transition in ('ASVD') 


--ASCASAT, ASVD, ASCONS, ASINACTIV, ASACTIV, ASOUT, ASTRANSF
delete a
from #Asset a 
where	
	exists(select 1 from 
			#AssetChanges c 
			where c.AssetCardId = a.AssetCardId and c.AssetCardSiteId = a.SiteId and c.DocumentDate < @StartDate and 
				c.Transition in ('ASCASAT', 'ASVD', 'ASOUT', 'ASTRANSF'))
				

--update a
--set FinalAssetValue=0
--from #Asset a     
--inner join #AssetChanges b on a.AssetCardId=b.AssetCardId and a.SiteId=b.SiteId  
--where b.DocumentDate between @StartDate and @EndDate  and  b.Transition in ('ASCASAT', 'ASVD', 'ASOUT', 'ASTRANSF') 

insert into #AssetValuation(		 
		AssetCardId, AssetCardSiteId, 		
		AssetValuationType, ValuationClass, 
		AcquisitionAndProductionCostsBegin, AcquisitionAndProductionCostsEnd,
		InvestmentSupport, AssetLifeYear, AssetLifeMonth, DepreciationPercentage,
		DepreciationMethod, AssetAddition, AssetDisposal, Transfers,		 
		ExtraordinaryDepreciationMethod, ExtraordinaryDepreciationAmountForPeriod)
select 
	a.AssetCardId, a.SiteId,
	'Contabil' as AssetValuationType, IsNull(m.StdAssetClass, a.AssetClass) as ValuationClass,
	IsNull(a.InitialAssetValue,0) as AcquisitionAndProductionCostsBegin, IsNull(a.FinalAssetValue,0) as AcquisitionAndProductionCostsEnd,
	0 as InvestmentSupport, null as AssetLifeYear, 
	ahd.LifeTime, round(case when ahd.LifeTime <> 0 then 100.00/ahd.LifeTime else 0 end, 2), 
	dt.DictionaryItemName as DepreciationMethod,
	0 as AssetAddition, 0 as AssetDisposal,	0 as Transfers,
	null as ExtraordinaryDepreciationMethod, 
	null as ExtraordinaryDepreciationAmountForPeriod
from #Asset a
join AssetHistoryDetail ahd (nolock) on ahd.AssetHistoryId = a.AssetHistoryIdAtDate and ahd.SiteId = a.AssetHistorySiteIdAtDate and ahd.AccSystemId = @DepreciationSystemId
join DictionaryItem dt (nolock) on dt.DictionaryItemId = ahd.DepreciationTypeId
left join D406_AssetClassMapping m (nolock) on m.ChAssetClass = a.AssetClass

update a
set 
	AssetAddition = case when isnull(ch.AssetValueChange,0) < 0 then 0 else ch.AssetValueChange end,
	AppreciationForPeriod = ch.ApreciationForPeriod,
	AssetDisposal = isnull(ch.AssetDisposal,0) - case when isnull(ch.AssetValueChange,0) < 0 then ch.AssetValueChange else 0 end,
	Transfers = ch.Transfers
from #AssetValuation a
inner join 
	(
		select 
			c.AssetCardId, c.AssetCardSiteId, 
			sum(case when c.IsAnualReeval <> 1 then c.AssetValueChange else 0 end) + sum(case when Transition in ('ASACHIZ') then c.FinalAssetValue else 0 end) as AssetValueChange,   
			--sum(case when c.IsAnualReeval = 1 then c.AssetValueChange else 0 end) as ApreciationForPeriod, --de analizat daca mai trebuie
			0 as ApreciationForPeriod, 
			sum(case when Transition in ('ASCASAT', 'ASOUT', 'ASVD') then c.InitialAssetValue else 0 end) as AssetDisposal,    
			sum(case when Transition in ('ASTRANSF') then c.InitialAssetValue else 0 end) as Transfers
		from #AssetChanges c
		where c.DocumentDate between @StartDate and @EndDate
		group by c.AssetCardId, c.AssetCardSiteId
	) ch on ch.AssetCardId = a.AssetCardId and ch.AssetCardSiteId = a.AssetCardSiteId

update a
set 
	BookValueBegin = IsNull(c.InitialAssetValue,0),
	BookValueEnd = IsNull(c.FinalAssetValue,0),
	AppreciationForPeriod = IsNull(a.AppreciationForPeriod, 0),
	AccumulatedDepreciation = 0,	
	DepreciationForPeriod = 0
from #AssetValuation a
inner join #Asset c on a.AssetCardId = c.AssetCardId and a.AssetCardSiteId = c.SiteId


update a
set 
	AccumulatedDepreciation = IsNull(ad.DepreciationValue,0),
	DepreciationPrevPeriod = IsNull(ad.DepreciationValue,0),
	--ExtraordinaryDepreciationAmountForPeriod = IsNull(ad.ExtraordinaryDepreciationValue,0),
	BookValueBegin = a.BookValueBegin - IsNull(ad.DepreciationValue,0)
from #Asset c 
inner join #AssetValuation a on c.AssetCardId = a.AssetCardId and c.SiteId = a.AssetCardSiteId
left join 
	(select ad.AssetCardId, ad.AssetCardSiteId, 
		sum(case when IsNull(ad.xtype, 0) = 2 and lower(PropertyValue) in ('ignore') then 0 else ad.DepreciationValue end) DepreciationValue,
		sum(case when IsNull(ad.xtype, 0) = 2 and lower(PropertyValue) in ('extraordinary') then ad.DepreciationValue else 0 end) ExtraordinaryDepreciationValue
		from AssetDepreciation ad (nolock) 
		left join 
			(AssetCardDetail acd (nolock)
			inner join Document d (nolock) on d.DocumentId = acd.OperationDocumentId and d.SiteId = acd.OperationSiteId and d.DocumentStateId = 36
			left join DocumentProperty dp (nolock) on dp.DocumentId = d.DocumentId and dp.SiteId = d.SiteId and dp.PropertyId = @ExclChangePropertyId
			) on acd.AssetHistoryId = ad.AssetHistoryId and acd.SiteId = ad.SiteId and ad.xtype <> 0
		where ad.AccSystemId = @DepreciationSystemId
		and IsNull(d.DocumentDate, ad.DepreciationDate) < @StartDate 
		group by ad.AssetCardId, ad.AssetCardSiteId) ad
		 on ad.AssetCardId = a.AssetCardId and ad.AssetCardSiteId = a.AssetCardSiteId
--where c.InitialAssetStateCode  in ( 'ASACTIV', 'ASCONS', 'ASCASAT')    


update a
set 
	DepreciationForPeriod = IsNull(ad.DepreciationValue,0),
	AccumulatedDepreciation = IsNull(a.AccumulatedDepreciation,0) + IsNull(ad.DepreciationValue,0) + IsNull(ad.AccumulatedDepreciation,0),
	ExtraordinaryDepreciationAmountForPeriod = IsNull(a.ExtraordinaryDepreciationAmountForPeriod, 0) + IsNull(ad.ExtraordinaryDepreciationValue,0),
	BookValueEnd = a.BookValueEnd - IsNull(a.AccumulatedDepreciation,0) - IsNull(ad.DepreciationValue,0) - IsNull(ad.AccumulatedDepreciation,0)
from #Asset c 
inner join #AssetValuation a on c.AssetCardId = a.AssetCardId and c.SiteId = a.AssetCardSiteId
left join 
	(select ad.AssetCardId, ad.AssetCardSiteId, 	
		sum(case 
				when IsNull(ad.xtype, 0) = 2 and lower(dpe.PropertyValue) in ('ignore') then 0 
				when IsNull(ad.xtype, 0) <> 0 and IsNull(dp.DocumentId, ttp.TransactionTypeId) is not null then 0
				else ad.DepreciationValue end) DepreciationValue,
		sum(case when IsNull(ad.xtype, 0) <> 0 and IsNull(dp.DocumentId, ttp.TransactionTypeId) is not null then ad.DepreciationValue else 0 end) AccumulatedDepreciation,
		sum(case when IsNull(ad.xtype, 0) = 2 and lower(dpe.PropertyValue) in ('extraordinary') then ad.DepreciationValue else 0 end) ExtraordinaryDepreciationValue
		from AssetDepreciation ad (nolock) 
		left join 
			(AssetCardDetail acd (nolock)
			inner join Document d (nolock) on d.DocumentId = acd.OperationDocumentId and d.SiteId = acd.OperationSiteId and d.DocumentStateId = 36
			left join DocumentProperty dpe (nolock) on dpe.DocumentId = d.DocumentId and dpe.SiteId = d.SiteId and dpe.PropertyId = @ExclChangePropertyId 
			left join DocumentProperty dp (nolock) on dp.DocumentId = d.DocumentId and dp.SiteId = d.SiteId and dp.PropertyId = @SAFTNOPropertyId and lower(dp.PropertyValue) in ('da', '1')
			left join (BusinessTransaction bta (nolock) 
					inner join TransactionTypeProperty ttp (nolock) on ttp.TransactionTypeId = bta.TransactionTypeId and ttp.PropertyId = @SAFTNOPropertyId and lower(ttp.PropertyValue) in ('da', '1'))
					on bta.DestDocId = d.DocumentId and bta.SiteId = d.SiteId
			) on acd.AssetHistoryId = ad.AssetHistoryId and acd.SiteId = ad.SiteId and ad.xtype <> 0
		where ad.AccSystemId = @DepreciationSystemId
		and IsNull(d.DocumentDate, ad.DepreciationDate) >= @StartDate and IsNull(d.DocumentDate, ad.DepreciationDate) <= @EndDate
		group by ad.AssetCardId, ad.AssetCardSiteId) ad
		 on ad.AssetCardId = a.AssetCardId and ad.AssetCardSiteId = a.AssetCardSiteId
		 
update v
set 
	v.BookValueBegin = 0,
	v.AssetAddition = v.BookValueBegin + ISNULL(v.AssetAddition,0) ,
	v.AcquisitionAndProductionCostsBegin = 0 
from #Asset a
inner join #AssetValuation v on v.AssetCardId = a.AssetCardId and v.AssetCardSiteId = a.SiteId
inner join Document d (nolock) on d.DocumentId = a.PIF_DocumentId and d.SiteId = a.PIF_SiteId
inner join DocumentProperty dp (nolock) on dp.DocumentId = d.DocumentId and dp.SiteId = d.SiteId and dp.PropertyId = @ExclChangePropertyId and lower(dp.PropertyValue) = 'pif with value'
where d.DocumentDate >= @StartDate and d.DocumentDate <= @EndDate and a.DateOfAcquisition <= @StartDate

insert into #AssetTransactionDetail (
DocumentId, DocumentDetailId, DocumentSiteId,
AssetCardId, AssetCardSiteId, 
AssetTransactionType,
Description,
AssetTransactionDate,
SupplierId,
SupplierName,
TransactionID,

AVAssetValuationType,
AVAcquisitionAndProductionCostsOnTransaction,
AVBookValueOnTransaction,
AVAssetTransactionAmount)
select 
ch.DocumentId,null, ch.SiteId,
ch.AssetCardId, ch.AssetCardSiteId,
case 
	when ch.DocumentTypeId in (3003,3014,3001,8015,10002, 3202) or (ch.DocumentTypeId in (8002,8003) and ch.IsAnualReeval = 2 and ch.AssetValueChange > 0)  then 10 --Purchase
	when ch.DocumentTypeId in (3018,1051,1012)  then 20 -- Sale of assets
	when ch.DocumentTypeId in (8004)  then 50 -- Fixed assets scraped
	when ch.DocumentTypeId in (8002,8003) and ch.IsAnualReeval <> 2 and ch.AssetValueChange < 0  then 60 -- Negative revaluation
	when ch.DocumentTypeId in (8002,8003) and ch.IsAnualReeval = 2 and ch.AssetValueChange < 0  then 100 -- Impairment adjustment for fixed assets
	when ch.DocumentTypeId in (8002,8003) and ch.IsAnualReeval <> 2 and ch.AssetValueChange >= 0 then 70 -- Pozitive revaluation
	when ch.DocumentTypeId in (8005,8016)  then 130 -- Other transactions 
	when ch.DocumentTypeId in (8009)  then 40 -- Internal transfer 
	else 130 -- Other transactions 
--30 -- Depreciation
--80 -- Inventory count positive adjustment
--90 -- Inventory count negative adjustment
--110 -- Reversal of impairment adjustments for fixed assets
--120 -- Goods granted free of charge
end as AssetTransactionType,
left(dcht.DocumentCode + ' ' + dch.DocumentNumber + ' din ' + convert(varchar(10), dch.DocumentDate, 23) + IsNull(' nr. inv. ' + a.InventoryNo, ''),250) as Description,
dch.DocumentDate as AssetTransactionDate,
null as SupplierId,
null as SupplierName,
IsNull(cast(x.AccBillId as varchar)+'_'+cast(x.SiteId as varchar), cast(dch.DocumentId as varchar)+'_'+cast(dch.SiteId as varchar)) as TransactionID,
null as AVAssetValuationType,
--la reevaluare prin modernizare trebuie diferenta de reevaluare
--la mijloc fix nou trebuie noua valoare
--la casare si vanzare 0
--la reevaluare obisnuita 0
case 
	when ch.DocumentTypeId in (3003,3014,3001,8015,10002,3202) then a.AquisitionValue -- Purchase??
	when ch.DocumentTypeId in (8006) and lower(dpe.PropertyValue) = 'pif with value' then ch.FinalAssetValue
	when ch.IsAnualReeval = 2 then ch.AssetValueChange
    else 0 
end as AVAcquisitionAndProductionCostsOnTransaction,

--la reevaluare prin modernizare trebuie diferenta de reevaluare
--la mijloc fix nou trebuie noua valoare
--la casare si vanzare valoarea ramasa
--la reevaluare obisnuita cresterea din reev
case 
	when ch.DocumentTypeId in (3003,3014,3001,8015,10002,3202) then a.AquisitionValue -- Purchase
	when ch.DocumentTypeId in (8006) and lower(dpe.PropertyValue) = 'pif with value' then ch.FinalAssetValue
	when ch.IsAnualReeval in (1, 2) then ch.AssetValueChange
	when ch.Transition in ('ASCASAT', 'ASOUT', 'ASVD') then -(ch.FinalAssetValue - IsNull(av.AccumulatedDepreciation,0))
    else 0 
end as AVBookValueOnTransaction,

--la reevaluare prin modernizare trebuie diferenta de reevaluare
--la mijloc fix nou trebuie noua valoare
--la vanzare trebuie diferenta dintre valoarea de vanzare si valoarea ramasa
--la reevaluare obisnuita cresterea din reev
case 
	when ch.DocumentTypeId in (3003,3014,3001,8015,10002, 3202) then a.AquisitionValue
	when ch.DocumentTypeId in (8006) and lower(dpe.PropertyValue) = 'pif with value' then ch.FinalAssetValue
	when ch.Transition in ('ASCASAT', 'ASOUT') then -(ch.FinalAssetValue - IsNull(av.AccumulatedDepreciation,0))    
	when Transition in ('ASVD') then ch.SalesValue -  ch.FinalAssetValue + IsNull(av.AccumulatedDepreciation,0)
	else ch.AssetValueChange
end as AVAssetTransactionAmount
from #AssetChanges ch
inner join #Asset a on a.AssetCardId = ch.AssetCardId and a.SiteId = ch.AssetCardSiteId
left join #AssetValuation av on av.AssetCardId = a.AssetCardId and av.AssetCardSiteId = a.SiteId
inner join Document dch  (nolock) on ch.DocumentId = dch.DocumentId and ch.SiteId = dch.SiteId
left join DocumentProperty dpe (nolock) on dpe.DocumentId = dch.DocumentId and dpe.SiteId = dch.SiteId and dpe.PropertyId = @ExclChangePropertyId
inner join DocumentType dcht  (nolock) on dch.DocumentTypeId = dcht.DocumentTypeId 
left join AccountancyBillXDocument x (nolock) on x.DocumentId = ch.DocumentId and x.SiteId = ch.SiteId and x.AccSystemId = @AccSystemId 
where ch.DocumentDate between @StartDate and @EndDate and IsNull(lower(dpe.PropertyValue), '') not in ('extraordinary', 'ignore')



insert into #AssetTransactionDetail (
DocumentId, DocumentDetailId, DocumentSiteId,
AssetCardId, AssetCardSiteId, 
AssetTransactionType,
Description,
AssetTransactionDate,
SupplierId,
SupplierName,
TransactionID,

AVAssetValuationType,
AVAcquisitionAndProductionCostsOnTransaction,
AVBookValueOnTransaction,
AVAssetTransactionAmount)
select  
a.DocumentId, a.DocumentDetailId, a.DocumentSiteId,
a.AssetCardId, a.AssetCardSiteId, 
a.AssetTransactionType,
a.Description,
a.AssetTransactionDate,
a.SupplierId,
a.SupplierName,
a.TransactionID,

a.AVAssetValuationType,
a.AVAcquisitionAndProductionCostsOnTransaction,
a.AVBookValueOnTransaction,
a.AVAssetTransactionAmount
from 
(select 
max(IsNull(d.DocumentId, bdd.DocumentId)) as DocumentId, null as DocumentDetailId, max(IsNull(d.SiteId, bdd.SiteId)) as DocumentSiteId,
a.AssetCardId, a.SiteId as AssetCardSiteId, 
case 
	when dpe.DocumentId is null or b.xtype <> 2  then 30 /*Depreciation*/ 
	when SUM(b.DepreciationValue) < 0 and b.xtype = 2 then 110
	when SUM(b.DepreciationValue) >= 0 and b.xtype = 2 then 100
end as AssetTransactionType,
case 
	when dpe.DocumentId is null or  b.xtype <> 2  then 'Depreciere'
	when SUM(b.DepreciationValue) < 0 and b.xtype = 2  then 'Ajustare'
	when SUM(b.DepreciationValue) >= 0 and b.xtype = 2  then 'Ajustare'
end + ' luna ' + right('00'+cast(month(IsNull(d.DocumentDate, b.DepreciationDate)) as varchar(10)), 2) + ' anul ' + cast(year(IsNull(d.DocumentDate, b.DepreciationDate)) as varchar(10)) + IsNull(' nr. inv. ' + a.InventoryNo, '') as Description,
IsNull(d.DocumentDate, DATEADD(month, 1,DATEADD(day, 1-DAY(b.DepreciationDate), b.DepreciationDate))-1)  as AssetTransactionDate,
null as SupplierId,
null as SupplierName,
coalesce(cast(max(x.AccBillId) as varchar)+'_'+cast(max(x.SiteId) as varchar), cast(max(d.DocumentId) as varchar)+'_'+cast(max(d.SiteId) as varchar), cast(max(bdd.DocumentId) as varchar)+'_'+cast(max(bdd.SiteId) as varchar)) as TransactionID,
null as AVAssetValuationType,
0 as AVAcquisitionAndProductionCostsOnTransaction,
- SUM(b.DepreciationValue) as AVBookValueOnTransaction,
- SUM(b.DepreciationValue) as AVAssetTransactionAmount
from #Asset a 
inner join AssetDepreciation b (nolock) on b.AssetCardId = a.AssetCardId and b.SiteId = a.SiteId and b.AccSystemId = @DepreciationSystemId
left join 
			(AssetCardDetail acd (nolock)
			inner join Document d (nolock) on d.DocumentId = acd.OperationDocumentId and d.SiteId = acd.OperationSiteId and d.DocumentStateId = 36
			left join DocumentProperty dp (nolock) on dp.DocumentId = d.DocumentId and dp.SiteId = d.SiteId and dp.PropertyId = @SAFTNOPropertyId and lower(PropertyValue) in ('da', '1')
			left join (BusinessTransaction bta (nolock) 
					inner join TransactionTypeProperty ttp (nolock) on ttp.TransactionTypeId = bta.TransactionTypeId and ttp.PropertyId = @SAFTNOPropertyId and lower(PropertyValue) in ('da', '1'))
					on bta.DestDocId = d.DocumentId and bta.SiteId = d.SiteId
			left join DocumentProperty dpe (nolock) on dpe.DocumentId = d.DocumentId and dpe.SiteId = d.SiteId and dpe.PropertyId = @ExclChangePropertyId
			) on acd.AssetHistoryId = b.AssetHistoryId and acd.SiteId = b.SiteId and b.xtype <> 0
left join (AssetDepreciationBillDetail bd (nolock) 
join DocumentDetail bdd (nolock) on bdd.DocumentDetailId = bd.AssetDepreciationBillDetailId and bdd.SiteId = bd.SiteId
join Document bddoc (nolock) on bddoc.DocumentId = bdd.DocumentId and bddoc.SiteId = bdd.SiteId and bddoc.DocumentStateId = 36
) on 
			bd.AssetCardId = a.AssetCardId and bd.SiteId = a.SiteId and bd.DepreciationDate = b.DepreciationDate and 
			bd.AccSystemId = b.AccSystemId and bd.xtype = b.xtype  and bd.AccSystemId = @DepreciationSystemId
left join AccountancyBillXDocument x (nolock) on x.DocumentId = bdd.DocumentId and x.SiteId = bdd.SiteId and x.AccSystemId = @AccSystemId
where IsNull(d.DocumentDate, b.DepreciationDate) between @StartDate and @EndDate
and (b.xtype = 0 or isnull(dp.DocumentId, ttp.TransactionTypeId) is null)
and not(IsNull(b.xtype, 0) = 1 and IsNull(lower(dpe.PropertyValue),'') in ('extraordinary'))
group by 
	DATEADD(month, 1,DATEADD(day, 1-DAY(IsNull(d.DocumentDate, b.DepreciationDate)), 
	IsNull(d.DocumentDate, b.DepreciationDate)))-1,
	a.AssetCardId, a.SiteId, a.InventoryNo, d.DocumentDate, b.DepreciationDate,
	dpe.DocumentId, b.xtype) a
where a.AVBookValueOnTransaction <> 0 and a.TransactionID is not null



update a
set BookValueEnd = 0, AccumulatedDepreciation = 0, AcquisitionAndProductionCostsEnd = 0
from #AssetValuation a     
inner join #AssetChanges b on a.AssetCardId=b.AssetCardId and a.AssetCardSiteId=b.SiteId 
where b.DocumentDate between @StartDate and @EndDate  and  b.Transition in ('ASCASAT', 'ASVD', 'ASOUT', 'ASTRANSF') 


insert into D406_Asset(
	ReportId,ReportSiteId, AssetCardId, AssetCardSiteId, AssetID,AccountID,
	Description,PartnerId,PurchaseOrderDate,DateOfAcquisition,
	StartUpDate,ExtraordinaryDepreciationMethod,ExtraordinaryDepreciationAmountForPeriod,
	AssetState,	RowNumber)
select 
	@ReportId, @ReportSiteId, a.AssetCardId, a.SiteId, a.InventoryNo, coalesce(m.StdAccountSymbol, m.SyntheticStdAccountSymbol, ac.AccountSymbol) as AccountID, 
	left(a.AssetDescription,250) as AssetDescription,
	a.PartnerId, a.PurchaseOrderDate, a.DateOfAcquisition, a.StartUpDate,
	a.ExtraordinaryDepreciationMethod, a.ExtraordinaryDepreciationAmountForPeriod, 
	a.FinalAssetStateCode,
	null as RowNumber
from #Asset a
left join AccountChart ac (nolock) on ac.AccountId = a.FixAssetAccountId
left join D406_AccountChartMapping m (nolock) on m.ReportId = @ReportId and m.ReportSiteId = @ReportSiteId and m.AccountId = a.FixAssetAccountId

update a
set a.ExtraordinaryDepreciationMethod = 'Ajustare', 
	a.ExtraordinaryDepreciationAmountForPeriod = - v.ExtraordinaryDepreciationAmountForPeriod
from D406_Asset a
inner join #AssetValuation v on v.AssetCardId = a.AssetCardId and v.AssetCardSiteId = a.AssetCardSiteId
where a.ReportId = @ReportId and a.ReportSiteId = @ReportSiteId and v.ExtraordinaryDepreciationAmountForPeriod <> 0

insert into D406_AssetValuation
(ReportId, ReportSiteId, AssetCardId, AssetCardSiteId,
AssetValuationType, ValuationClass, AcquisitionAndProductionCostsBegin, AcquisitionAndProductionCostsEnd,
InvestmentSupport, AssetLifeYear, AssetLifeMonth, AssetAddition, Transfers, AssetDisposal, BookValueBegin, DepreciationMethod, 
DepreciationPercentage, DepreciationForPeriod, AppreciationForPeriod, AccumulatedDepreciation, BookValueEnd)
select @ReportId, @ReportSiteId, a.AssetCardId, a.AssetCardSiteId, a.AssetValuationType, a.ValuationClass, 
a.AcquisitionAndProductionCostsBegin, a.AcquisitionAndProductionCostsEnd,
a.InvestmentSupport, a.AssetLifeYear, a.AssetLifeMonth, a.AssetAddition, 
a.Transfers, - a.AssetDisposal, a.BookValueBegin, a.DepreciationMethod, 
a.DepreciationPercentage, - a.DepreciationForPeriod + ExtraordinaryDepreciationAmountForPeriod, a.AppreciationForPeriod, 
- a.AccumulatedDepreciation, a.BookValueEnd
from #AssetValuation a

insert into D406_AssetTransactionDetail
(ReportId, ReportSiteId, DocumentId, DocumentDetailId, DocumentSiteId, AssetCardId, 
AssetCardSiteId, AssetTransactionType, Description, AssetTransactionDate, SupplierId,
SupplierName, TransactionID, AVAssetValuationType, AVAcquisitionAndProductionCostsOnTransaction, 
AVBookValueOnTransaction, AVAssetTransactionAmount,
RowNumber)
select @ReportId, @ReportSiteId, DocumentId, DocumentDetailId, DocumentSiteId, AssetCardId, 
AssetCardSiteId, AssetTransactionType, Description, AssetTransactionDate, SupplierId,
SupplierName, TransactionID, AVAssetValuationType, AVAcquisitionAndProductionCostsOnTransaction, 
AVBookValueOnTransaction, AVAssetTransactionAmount, null as RowNumber
from #AssetTransactionDetail a


exec uspD406_ComputeData_ProcessAssetImportedData  @ReportId,  @ReportSiteId 


 update gl
 set RowNumber = h.RowNumber
 from D406_Asset gl
 inner join 
	(select 
	DENSE_RANK() OVER(ORDER BY d.RowId) as RowNumber,
	d.RowId
	from D406_Asset d (nolock)
	where d.ReportId = @ReportId and d.ReportSiteId = @ReportSiteId) h
	on gl.ReportId = @ReportId and gl.ReportSiteId = @ReportSiteId and gl.RowId = h.RowId

 update gl
 set RowNumber = h.RowNumber
 from D406_AssetTransactionDetail gl
 inner join 
	(select 
	ROW_NUMBER() OVER(ORDER BY d.DocumentId, d.DocumentSiteId) as RowNumber,
	d.RowId
	from D406_AssetTransactionDetail d (nolock)
	where d.ReportId = @ReportId and d.ReportSiteId = @ReportSiteId) h
	on gl.ReportId = @ReportId and gl.ReportSiteId = @ReportSiteId and gl.RowId = h.RowId
end

GO
