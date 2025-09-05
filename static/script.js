// Variables globales
let display = '';
let shouldResetDisplay = false;

// Éléments DOM
const expressionEl = document.getElementById('expression');
const resultEl = document.getElementById('result');

// Mise à jour de l'affichage
function updateDisplay() {
    expressionEl.textContent = display || '';
    if (!display) {
        resultEl.textContent = '0';
    }
}

// Ajouter un nombre
function appendNumber(num) {
    if (shouldResetDisplay) {
        display = '';
        shouldResetDisplay = false;
    }
    
    if (num === '.' && getCurrentNumber().includes('.')) {
        return;
    }
    
    if (num === '.' && getCurrentNumber() === '') {
        display += '0';
    }
    
    display += num;
    updateDisplay();
}

// Ajouter un opérateur
function appendOperator(op) {
    if (display === '') {
        if (op === '-') {
            display = '-';
        }
        return;
    }
    
    const lastChar = display[display.length - 1];
    if (['+', '-', '*', '/'].includes(lastChar)) {
        display = display.slice(0, -1) + op;
    } else {
        display += op;
    }
    
    updateDisplay();
    shouldResetDisplay = false;
}

// Obtenir le nombre actuel
function getCurrentNumber() {
    const parts = display.split(/[+\-*/]/);
    return parts[parts.length - 1] || '';
}

// Effacer tout
function clearAll() {
    display = '';
    updateDisplay();
    resultEl.classList.remove('error');
}

// Supprimer le dernier caractère
function deleteLast() {
    display = display.slice(0, -1);
    updateDisplay();
}

// Calculer
async function calculate() {
    if (!display) return;
    
    try {
        const response = await fetch('/api/calculate', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ expression: display })
        });
        
        const data = await response.json();
        
        if (data.error) {
            resultEl.textContent = 'Erreur';
            resultEl.classList.add('error');
        } else {
            let result = parseFloat(data.result);
            if (result % 1 !== 0) {
                result = parseFloat(result.toFixed(10));
            }
            resultEl.textContent = result.toString();
            resultEl.classList.remove('error');
        }
        
        shouldResetDisplay = true;
    } catch (error) {
        resultEl.textContent = 'Erreur';
        resultEl.classList.add('error');
        shouldResetDisplay = true;
    }
}

// Gestion du clavier
document.addEventListener('keydown', (e) => {
    if (e.key >= '0' && e.key <= '9' || e.key === '.') {
        e.preventDefault();
        appendNumber(e.key);
    } else if (e.key === '+') {
        e.preventDefault();
        appendOperator('+');
    } else if (e.key === '-') {
        e.preventDefault();
        appendOperator('-');
    } else if (e.key === '*') {
        e.preventDefault();
        appendOperator('*');
    } else if (e.key === '/') {
        e.preventDefault();
        appendOperator('/');
    } else if (e.key === 'Enter' || e.key === '=') {
        e.preventDefault();
        calculate();
    } else if (e.key === 'Escape') {
        e.preventDefault();
        clearAll();
    } else if (e.key === 'Backspace') {
        e.preventDefault();
        deleteLast();
    }
});

// Initialisation
updateDisplay();
