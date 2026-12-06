USE [B]
GO
/****** Object:  StoredProcedure [dbo].[pFactura]    Script Date: 06.12.2026 10:00:00 ******/
SET ANSI_NULLS ON
GO
SET QUOTED_IDENTIFIER ON
GO
IF  EXISTS (SELECT * FROM sys.objects WHERE object_id = OBJECT_ID(N'[dbo].[pFactura]') AND type in (N'P', N'PC'))
DROP PROCEDURE [dbo].[pFactura]
GO
/****** Object:  StoredProcedure [dbo].[pFactura]    Script Date: 06.12.2026 10:00:00 ******/
SET ANSI_NULLS ON
GO
SET QUOTED_IDENTIFIER ON
GO
CREATE PROCEDURE [dbo].[pFactura]
 @Id int
AS
BEGIN
 SET NOCOUNT ON
 SELECT * FROM Factura WHERE Id = @Id
END
GO
