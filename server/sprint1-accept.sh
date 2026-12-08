# Cascade 服务端骨架验收脚本 —— Sprint 1
# 用法: bash sprint1-accept.sh (需服务端在 127.0.0.1:17800 跑着)

set -e
BASE="http://127.0.0.1:17800"
EMAIL="test@example.com"

echo "=== 1. 注册 ==="
REG=$(curl -sS -X POST "$BASE/api/v1/auth/register" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL\",\"password\":\"test123\"}")
echo "$REG"

echo "=== 2. 发验证码 ==="
curl -sS -X POST "$BASE/api/v1/auth/code/send" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL\"}" | head -c 200
echo ""

# 服务端 stdout 打印验证码，从服务端日志取
CODE=$(grep "\[CODE\] register" ../server-build.log 2>/dev/null | tail -1 | grep -oP 'code: \K\S+' || echo "NEED_MANUAL")

echo "=== 3. 验证码登录 ==="
LOGIN=$(curl -sS -X POST "$BASE/api/v1/auth/code/verify" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL\",\"code\":\"$CODE\"}")
echo "$LOGIN" | head -c 300
TOKEN=$(echo "$LOGIN" | grep -oP '"accessToken":"\K[^"]+')
echo ""
echo "TOKEN: ${TOKEN:0:20}..."

echo "=== 4. /me ==="
curl -sS "$BASE/api/v1/me" -H "Authorization: Bearer $TOKEN" | head -c 200
echo ""

echo "=== 5. Sync push ==="
PUSH=$(curl -sS -X PUT "$BASE/api/v1/sync/items" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"deviceId":"dev-1","items":[{"key":"general.locale","value":"zh-CN","version":0,"deleted":false}]}')
echo "$PUSH"

echo "=== 6. Sync pull ==="
curl -sS "$BASE/api/v1/sync/items?since=0" \
  -H "Authorization: Bearer $TOKEN" | head -c 300
echo ""

echo "=== 7. Sync SSE events ==="
curl -sS --max-time 2 "$BASE/api/v1/sync/events" \
  -H "Authorization: Bearer $TOKEN"
echo ""

echo "=== 8. Logout ==="
curl -sS -X POST "$BASE/api/v1/auth/logout" \
  -H "Authorization: Bearer $TOKEN"
echo ""

echo "=== ALL DONE ==="
