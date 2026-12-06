UPDATE f SET f.Id = 2 FROM dbo.Factura f JOIN dbo.X x ON x.a = f.Id
GO
UPDATE f SET Id = 3 FROM dbo.Factura AS f
GO