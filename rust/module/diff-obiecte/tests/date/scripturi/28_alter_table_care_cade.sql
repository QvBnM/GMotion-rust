ALTER TABLE dbo.Factura ADD Total money NULL
GO
ALTER TABLE dbo.Factura DROP COLUMN Nimic
GO
IF COL_LENGTH('dbo.Factura', 'Total') IS NULL ALTER TABLE dbo.Factura ADD Total money
GO
ALTER TABLE dbo.Factura ADD Noua int NULL
GO
ALTER TABLE dbo.Factura ALTER COLUMN Noua bigint NULL
GO
