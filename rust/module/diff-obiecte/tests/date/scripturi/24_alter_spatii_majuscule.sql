alter procedure dbo.pFactura
 @Id int
AS
BEGIN
 SET NOCOUNT ON
 select * FROM Factura WHERE Id = @Id
END