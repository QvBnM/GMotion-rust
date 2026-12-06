-- versiunea 2.1, modificat de Ion
CREATE PROCEDURE [dbo].[pFactura]
 @Id int
AS
BEGIN
 SET NOCOUNT ON
 SELECT * FROM Factura WHERE Id = @Id
END
GO