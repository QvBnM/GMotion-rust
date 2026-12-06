:setvar Baza B
USE [$(Baza)]
GO
:r .\alt_fisier.sql
CREATE PROC dbo.pS AS SELECT 1
GO