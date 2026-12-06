IF OBJECT_ID('dbo.pFactura', 'P') IS NOT NULL DROP PROC dbo.pFactura;
GO
CREATE PROCEDURE [dbo].[pFactura]
 @Id int
AS
BEGIN
 SET NOCOUNT ON
 SELECT Id FROM Factura WHERE Id = @Id
END
GO