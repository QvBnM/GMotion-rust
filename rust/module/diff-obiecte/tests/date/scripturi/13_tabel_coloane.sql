IF NOT EXISTS (SELECT * FROM sys.columns WHERE object_id = OBJECT_ID('dbo.Factura') AND name = 'Moneda')
  ALTER TABLE dbo.Factura ADD Moneda varchar(3) NULL
GO
ALTER TABLE dbo.Factura ADD Total decimal(18,2) NULL
GO