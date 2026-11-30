import { View } from './View.js';
import { UserForm } from './UserForm.js';
import { UserShow } from './UserShow.js';

export class UserEdit extends View {
  regionsMap() {
    return {
      userShow: '.user-show',
      userForm: '.user-form'
    };
  }

  onRender() {
    new UserShow(this.regions.userShow, this.model).render();
    new UserForm(this.regions.userForm, this.model).render();
  }

  template() {
    return `
      <div>
        <div class="user-show"></div>
        <div class="user-form"></div>
      </div>
    `;
  }
}
