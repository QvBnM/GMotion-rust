EXEC /* x */ ('CREATE VIEW dbo.v1 AS SELECT 1 AS a')
GO
EXECUTE sys.sp_executesql N'CREATE VIEW dbo.v2 AS SELECT @p AS a', N'@p int', @p = 1
GO