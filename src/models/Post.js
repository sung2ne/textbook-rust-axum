const { DataTypes } = require('sequelize');

module.exports = (sequelize) => {
  const Post = sequelize.define('Post', {
    id: {
      type: DataTypes.INTEGER,
      primaryKey: true,
      autoIncrement: true,
    },
    title: {
      type: DataTypes.STRING(200),
      allowNull: false,
    },
    content: {
      type: DataTypes.TEXT,
      allowNull: false,
    },
    author_id: {
      type: DataTypes.INTEGER,
      allowNull: false,
    },
  }, {
    tableName: 'posts',
    underscored: true,
  });

  Post.associate = (models) => {
    Post.belongsTo(models.User, { foreignKey: 'author_id' });
    Post.hasMany(models.Comment, { foreignKey: 'post_id' });
  };

  return Post;
};
