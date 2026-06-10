from fastapi import FastAPI

app = FastAPI(title="my-new-api")

@app.get("/")
def read_root():
    return {"message": "Hello from my-new-api!"}