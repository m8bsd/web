import { CollectionView } from './CollectionView.js';
import { UserShow } from './UserShow.js';

export class UserList extends CollectionView {
  renderItem(model, itemParent) {
    new UserShow(itemParent, model).render();
  }
}
