<script>
  import { onMount } from 'svelte';
  import {
    AlertCircle,
    CalendarDays,
    CheckCircle2,
    Circle,
    Clock3,
    Pencil,
    LoaderCircle,
    Plus,
    RefreshCcw,
    Save,
    Trash2,
    X
  } from '@lucide/svelte';

  let todos = [];
  let draft = '';
  let descriptionDraft = '';
  let priorityDraft = 'normal';
  let dueDateDraft = '';
  let error = '';
  let filter = 'all';
  let loading = true;
  let saving = false;
  let busyIds = new Set();
  let editingId = null;
  let editTitle = '';
  let editDescription = '';
  let editPriority = 'normal';
  let editDueDate = '';

  const filters = [
    { id: 'all', label: 'All' },
    { id: 'active', label: 'Active' },
    { id: 'done', label: 'Done' }
  ];
  const dueDateShortcuts = [
    { id: 'today', label: 'Today' },
    { id: 'tomorrow', label: 'Tomorrow' },
    { id: 'weekend', label: 'Weekend' },
    { id: 'next-week', label: 'Next week' }
  ];

  $: remaining = todos.filter((todo) => !todo.completed).length;
  $: completed = todos.length - remaining;
  $: visibleTodos = todos.filter((todo) => {
    if (filter === 'active') return !todo.completed;
    if (filter === 'done') return todo.completed;
    return true;
  });

  onMount(loadTodos);

  async function request(path, options = {}) {
    const response = await fetch(path, {
      ...options,
      headers: {
        ...(options.body ? { 'Content-Type': 'application/json' } : {}),
        ...options.headers
      }
    });

    if (!response.ok) {
      let message = `${response.status} ${response.statusText}`;
      try {
        const problem = await response.json();
        message = problem.message || problem.error || message;
      } catch {
        // Keep the HTTP status fallback when the body is not JSON.
      }
      throw new Error(message);
    }

    if (response.status === 204) {
      return null;
    }

    return response.json();
  }

  async function loadTodos() {
    loading = true;
    error = '';

    try {
      todos = await request('/todos');
    } catch (err) {
      error = err.message;
    } finally {
      loading = false;
    }
  }

  async function addTodo() {
    const title = draft.trim();
    if (!title || saving) return;

    saving = true;
    error = '';

    try {
      const todo = await request('/todos', {
        method: 'POST',
        body: JSON.stringify({
          title,
          description: descriptionDraft,
          priority: priorityDraft,
          due_date: dueDateDraft
        })
      });
      todos = [...todos, todo];
      draft = '';
      descriptionDraft = '';
      priorityDraft = 'normal';
      dueDateDraft = '';
      filter = 'all';
    } catch (err) {
      error = err.message;
    } finally {
      saving = false;
    }
  }

  async function toggleTodo(todo) {
    const nextCompleted = !todo.completed;
    markBusy(todo.id, true);
    error = '';
    todos = todos.map((item) =>
      item.id === todo.id ? { ...item, completed: nextCompleted } : item
    );

    try {
      const updated = await request(`/todos/${todo.id}`, {
        method: 'PATCH',
        body: JSON.stringify({ completed: nextCompleted })
      });
      todos = todos.map((item) => (item.id === todo.id ? updated : item));
    } catch (err) {
      todos = todos.map((item) =>
        item.id === todo.id ? { ...item, completed: todo.completed } : item
      );
      error = err.message;
    } finally {
      markBusy(todo.id, false);
    }
  }

  function startEdit(todo) {
    editingId = todo.id;
    editTitle = todo.title;
    editDescription = todo.description || '';
    editPriority = todo.priority || 'normal';
    editDueDate = todo.due_date || '';
  }

  function cancelEdit() {
    editingId = null;
    editTitle = '';
    editDescription = '';
    editPriority = 'normal';
    editDueDate = '';
  }

  async function saveEdit(todo) {
    const title = editTitle.trim();
    if (!title || busyIds.has(todo.id)) return;

    markBusy(todo.id, true);
    error = '';

    try {
      const updated = await request(`/todos/${todo.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          title,
          description: editDescription,
          priority: editPriority,
          due_date: editDueDate
        })
      });
      todos = todos.map((item) => (item.id === todo.id ? updated : item));
      cancelEdit();
    } catch (err) {
      error = err.message;
    } finally {
      markBusy(todo.id, false);
    }
  }

  async function deleteTodo(todo) {
    const previous = todos;
    markBusy(todo.id, true);
    error = '';
    todos = todos.filter((item) => item.id !== todo.id);

    try {
      await request(`/todos/${todo.id}`, { method: 'DELETE' });
    } catch (err) {
      todos = previous;
      error = err.message;
    } finally {
      markBusy(todo.id, false);
    }
  }

  function markBusy(id, busy) {
    const next = new Set(busyIds);
    if (busy) {
      next.add(id);
    } else {
      next.delete(id);
    }
    busyIds = next;
  }

  function priorityLabel(priority) {
    if (priority === 'high') return 'High';
    if (priority === 'low') return 'Low';
    return 'Normal';
  }

  function formatTimestamp(value) {
    if (!value) return '';
    return new Intl.DateTimeFormat(undefined, {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: '2-digit'
    }).format(new Date(value * 1000));
  }

  function setCreateDueDate(shortcut) {
    dueDateDraft = shortcutDate(shortcut);
  }

  function setEditDueDate(shortcut) {
    editDueDate = shortcutDate(shortcut);
  }

  function shortcutDate(shortcut) {
    if (shortcut === 'today') return localDateString(0);
    if (shortcut === 'tomorrow') return localDateString(1);
    if (shortcut === 'next-week') return localDateString(7);
    if (shortcut === 'weekend') return localDateString(daysUntilWeekend());
    return '';
  }

  function daysUntilWeekend() {
    const today = new Date().getDay();
    if (today === 0 || today === 6) return 0;
    return 6 - today;
  }

  function localDateString(offsetDays = 0) {
    const date = new Date();
    date.setHours(12, 0, 0, 0);
    date.setDate(date.getDate() + offsetDays);
    return [
      date.getFullYear(),
      String(date.getMonth() + 1).padStart(2, '0'),
      String(date.getDate()).padStart(2, '0')
    ].join('-');
  }

  function dueDateLabel(value) {
    if (!value) return 'No due date';

    if (value === localDateString(0)) return 'Today';
    if (value === localDateString(1)) return 'Tomorrow';
    if (value === localDateString(7)) return 'Next week';

    const date = dateFromInput(value);
    if (!date) return value;

    return new Intl.DateTimeFormat(undefined, {
      weekday: 'short',
      month: 'short',
      day: 'numeric'
    }).format(date);
  }

  function dateFromInput(value) {
    const [year, month, day] = value.split('-').map(Number);
    if (!year || !month || !day) return null;
    return new Date(year, month - 1, day, 12, 0, 0);
  }
</script>

<svelte:head>
  <title>Todo List API</title>
</svelte:head>

<main class="page-shell">
  <section class="workspace" aria-labelledby="page-title">
    <header class="masthead">
      <div>
        <p class="eyebrow">ruw API</p>
        <h1 id="page-title">Todo List</h1>
      </div>

      <button class="icon-button" type="button" title="Refresh todos" on:click={loadTodos}>
        {#if loading}
          <LoaderCircle size="18" class="spin" />
        {:else}
          <RefreshCcw size="18" />
        {/if}
      </button>
    </header>

    <form class="composer" on:submit|preventDefault={addTodo}>
      <div class="composer-fields">
        <input
          bind:value={draft}
          aria-label="New todo title"
          maxlength="120"
          placeholder="New todo"
          disabled={saving}
        />
        <textarea
          bind:value={descriptionDraft}
          aria-label="New todo description"
          maxlength="280"
          placeholder="Description"
          rows="2"
          disabled={saving}
        ></textarea>
        <div class="field-row">
          <select bind:value={priorityDraft} aria-label="New todo priority" disabled={saving}>
            <option value="low">Low priority</option>
            <option value="normal">Normal priority</option>
            <option value="high">High priority</option>
          </select>
          <div class="smart-date">
            <div class="date-input-row">
              <input
                bind:value={dueDateDraft}
                aria-label="New todo due date"
                type="date"
                disabled={saving}
              />
              <button
                class="date-clear"
                type="button"
                title="Clear due date"
                disabled={!dueDateDraft || saving}
                on:click={() => (dueDateDraft = '')}
              >
                <X size="16" />
              </button>
            </div>
            <div class="date-label">
              <CalendarDays size="14" />
              <span>{dueDateLabel(dueDateDraft)}</span>
            </div>
            <div class="date-shortcuts" aria-label="Due date shortcuts">
              {#each dueDateShortcuts as shortcut}
                <button
                  type="button"
                  class:active={dueDateDraft === shortcutDate(shortcut.id)}
                  disabled={saving}
                  on:click={() => setCreateDueDate(shortcut.id)}
                >
                  {shortcut.label}
                </button>
              {/each}
            </div>
          </div>
        </div>
      </div>
      <button class="primary-action" type="submit" disabled={!draft.trim() || saving}>
        {#if saving}
          <LoaderCircle size="18" class="spin" />
        {:else}
          <Plus size="18" />
        {/if}
        <span>Add</span>
      </button>
    </form>

    <div class="summary-row" aria-live="polite">
      <div class="metric">
        <span>{remaining}</span>
        <small>open</small>
      </div>
      <div class="metric">
        <span>{completed}</span>
        <small>done</small>
      </div>

      <div class="segmented" role="tablist" aria-label="Todo filter">
        {#each filters as option}
          <button
            type="button"
            role="tab"
            aria-selected={filter === option.id}
            class:active={filter === option.id}
            on:click={() => (filter = option.id)}
          >
            {option.label}
          </button>
        {/each}
      </div>
    </div>

    {#if error}
      <div class="notice" role="status">
        <AlertCircle size="18" />
        <span>{error}</span>
      </div>
    {/if}

    <section class="todo-list" aria-label="Todos">
      {#if loading}
        <div class="empty-state">
          <LoaderCircle size="22" class="spin" />
          <span>Loading</span>
        </div>
      {:else if visibleTodos.length === 0}
        <div class="empty-state">
          <Circle size="22" />
          <span>{todos.length === 0 ? 'No todos' : 'Nothing here'}</span>
        </div>
      {:else}
        {#each visibleTodos as todo (todo.id)}
          <article class:done={todo.completed} class="todo-item">
            <button
              class="toggle-button"
              type="button"
              title={todo.completed ? 'Mark active' : 'Mark done'}
              disabled={busyIds.has(todo.id)}
              on:click={() => toggleTodo(todo)}
            >
              {#if todo.completed}
                <CheckCircle2 size="22" />
              {:else}
                <Circle size="22" />
              {/if}
            </button>

            {#if editingId === todo.id}
              <div class="edit-panel">
                <input
                  bind:value={editTitle}
                  aria-label="Edit todo title"
                  maxlength="120"
                  disabled={busyIds.has(todo.id)}
                />
                <textarea
                  bind:value={editDescription}
                  aria-label="Edit todo description"
                  maxlength="280"
                  rows="2"
                  disabled={busyIds.has(todo.id)}
                ></textarea>
                <div class="field-row">
                  <select bind:value={editPriority} aria-label="Edit todo priority">
                    <option value="low">Low priority</option>
                    <option value="normal">Normal priority</option>
                    <option value="high">High priority</option>
                  </select>
                  <div class="smart-date">
                    <div class="date-input-row">
                      <input bind:value={editDueDate} aria-label="Edit todo due date" type="date" />
                      <button
                        class="date-clear"
                        type="button"
                        title="Clear due date"
                        disabled={!editDueDate || busyIds.has(todo.id)}
                        on:click={() => (editDueDate = '')}
                      >
                        <X size="16" />
                      </button>
                    </div>
                    <div class="date-label">
                      <CalendarDays size="14" />
                      <span>{dueDateLabel(editDueDate)}</span>
                    </div>
                    <div class="date-shortcuts" aria-label="Edit due date shortcuts">
                      {#each dueDateShortcuts as shortcut}
                        <button
                          type="button"
                          class:active={editDueDate === shortcutDate(shortcut.id)}
                          disabled={busyIds.has(todo.id)}
                          on:click={() => setEditDueDate(shortcut.id)}
                        >
                          {shortcut.label}
                        </button>
                      {/each}
                    </div>
                  </div>
                </div>
              </div>
            {:else}
              <div class="todo-content">
                <span class="todo-title">{todo.title}</span>
                {#if todo.description}
                  <p>{todo.description}</p>
                {/if}
                <div class="todo-meta">
                  <span class:high={todo.priority === 'high'} class:low={todo.priority === 'low'} class="priority-pill">
                    {priorityLabel(todo.priority)}
                  </span>
                  {#if todo.due_date}
                    <span><CalendarDays size="14" /> {todo.due_date}</span>
                  {/if}
                  <span><Clock3 size="14" /> {formatTimestamp(todo.updated_at)}</span>
                </div>
              </div>
            {/if}

            <div class="todo-actions">
              {#if editingId === todo.id}
                <button
                  class="icon-button"
                  type="button"
                  title="Save todo"
                  disabled={!editTitle.trim() || busyIds.has(todo.id)}
                  on:click={() => saveEdit(todo)}
                >
                  {#if busyIds.has(todo.id)}
                    <LoaderCircle size="18" class="spin" />
                  {:else}
                    <Save size="18" />
                  {/if}
                </button>
                <button
                  class="icon-button"
                  type="button"
                  title="Cancel edit"
                  disabled={busyIds.has(todo.id)}
                  on:click={cancelEdit}
                >
                  <X size="18" />
                </button>
              {:else}
                <button
                  class="icon-button"
                  type="button"
                  title="Edit todo"
                  disabled={busyIds.has(todo.id)}
                  on:click={() => startEdit(todo)}
                >
                  <Pencil size="18" />
                </button>
                <button
                  class="icon-button danger"
                  type="button"
                  title="Delete todo"
                  disabled={busyIds.has(todo.id)}
                  on:click={() => deleteTodo(todo)}
                >
                  {#if busyIds.has(todo.id)}
                    <LoaderCircle size="18" class="spin" />
                  {:else}
                    <Trash2 size="18" />
                  {/if}
                </button>
              {/if}
            </div>
          </article>
        {/each}
      {/if}
    </section>
  </section>
</main>
