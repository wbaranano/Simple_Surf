// filepath: /Users/williambaranano/Desktop/Rust/engine/static/app.js
document.addEventListener("DOMContentLoaded", function() {
    const form = document.getElementById("urlForm");
    const resultsDiv = document.getElementById("results");

    form.addEventListener("submit", function(event) {
        event.preventDefault();
        indexSite();
    });

    const searchForm = document.getElementById("searchForm");
    searchForm.addEventListener("submit", function(event) {
        event.preventDefault();
        search();
    });
});

async function indexSite() {
    const url = document.getElementById('url').value;
    const res = await fetch('/api/index', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ url })
    });
    const data = await res.json();
    document.getElementById('result').innerText = data.message || data.status;
}

async function search() {
    const query = document.getElementById('query').value;
    const res = await fetch(`/api/search?query=${encodeURIComponent(query)}`);
    const results = await res.json();
    document.getElementById('search_results').innerHTML =
        results.length
            ? results.map(u => `<div><a href="${u}" target="_blank">${u}</a></div>`).join('')
            : 'No results found.';
}