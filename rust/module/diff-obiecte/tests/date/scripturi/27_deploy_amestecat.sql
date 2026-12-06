/* Deploy release 4.12 - amestecat, ca in practica */
SET NOCOUNT ON
SET XACT_ABORT ON
GO
PRINT 'Incepe deploy'
GO
-- 1. coloana noua, protejata
IF NOT EXISTS (SELECT 1 FROM sys.columns WHERE object_id = OBJECT_ID('dbo.Factura') AND name = 'Moneda')
    ALTER TABLE dbo.Factura ADD Moneda char(3) NULL
GO
-- 2. date de configurare
INSERT INTO dbo.Property (PropertyId, PropertyCode) VALUES (101, 'MONEDA_IMPLICITA')
UPDATE dbo.Property SET PropertyCode = 'RON' WHERE PropertyId = 101
DELETE FROM dbo.Property WHERE PropertyId = 99
GO
-- 3. tranzactie cu TRY/CATCH si migrare prin tabel temporar
BEGIN TRY
    BEGIN TRAN
    SELECT Id, Total INTO #vechi FROM dbo.Factura
    UPDATE dbo.Factura SET Moneda = 'RON' WHERE Moneda IS NULL
    INSERT INTO dbo.Factura (Id, Total) SELECT Id, Total FROM #vechi WHERE 1 = 0
    DROP TABLE #vechi
    COMMIT
END TRY
BEGIN CATCH
    IF @@TRANCOUNT > 0 ROLLBACK
    DECLARE @m nvarchar(4000) = ERROR_MESSAGE()
    RAISERROR(@m, 16, 1)
END CATCH
GO
-- 4. procedura modificata
ALTER PROCEDURE [dbo].[pFactura]
 @Id int
AS
BEGIN
 SET NOCOUNT ON
 SELECT Id, Total, Moneda FROM Factura WHERE Id = @Id
END
GO
-- 5. procedura doar apelata (nu se schimba)
EXEC dbo.pFactura @Id = 1
DECLARE @t TABLE (x int)
INSERT INTO @t EXEC rap.pRaport
GO
-- 6. view identic, rescris
CREATE OR ALTER VIEW dbo.vClient AS SELECT Id, Nume FROM Client
GO
-- 7. index, constrangere, statistici
CREATE NONCLUSTERED INDEX IX_Factura_Moneda ON dbo.Factura (Moneda) INCLUDE (Total)
ALTER TABLE dbo.Factura ADD CONSTRAINT DF_Factura_Moneda DEFAULT 'RON' FOR Moneda
ALTER TABLE dbo.Factura WITH CHECK ADD CONSTRAINT FK_Factura_Property FOREIGN KEY (Id) REFERENCES dbo.Property (PropertyId)
UPDATE STATISTICS dbo.Factura
GO
-- 8. functie stearsa, functie noua
DROP FUNCTION IF EXISTS dbo.fTotal
GO
CREATE FUNCTION dbo.fTotalCuTva (@x decimal(18,2)) RETURNS decimal(18,2)
AS BEGIN RETURN @x * 1.19 END
GO
-- 9. trigger dezactivat pe durata unei corectii
DISABLE TRIGGER dbo.trgFactura ON dbo.Factura
UPDATE dbo.Factura SET Total = 0 WHERE Total < 0
ENABLE TRIGGER dbo.trgFactura ON dbo.Factura
GO
-- 10. tip nou, tabel nou, cursor
CREATE TYPE dbo.ListaId AS TABLE (Id int)
GO
CREATE TABLE dbo.Jurnal (Id int IDENTITY PRIMARY KEY, Text nvarchar(200))
GO
DECLARE c CURSOR FOR SELECT Id FROM dbo.Factura
OPEN c
CLOSE c
DEALLOCATE c
GO
-- 11. coloana scoasa, drepturi
ALTER TABLE dbo.Property DROP COLUMN PropertyCode
GRANT EXECUTE ON dbo.fTotalCuTva TO RolAplicatie
GO
PRINT 'Gata'
GO
