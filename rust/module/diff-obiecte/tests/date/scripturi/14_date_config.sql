IF NOT EXISTS (SELECT 1 FROM Property WHERE PropertyCode = 'SAFT_NO')
  INSERT INTO Property (PropertyId, PropertyCode) VALUES (900, 'SAFT_NO')
GO
UPDATE dbo.Property SET PropertyCode = 'X' WHERE PropertyId = 1
GO