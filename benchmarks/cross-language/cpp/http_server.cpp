#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <ws2tcpip.h>
#include <string>
#include <thread>
#pragma comment(lib, "Ws2_32.lib")

static constexpr char RESPONSE[] = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 13\r\nConnection: keep-alive\r\n\r\nHello, World!";

static void serve(SOCKET socket) {
    std::string input;
    char chunk[1024];
    for (;;) {
        const int n = recv(socket, chunk, sizeof(chunk), 0);
        if (n <= 0) break;
        input.append(chunk, n);
        for (;;) {
            const auto end = input.find("\r\n\r\n");
            if (end == std::string::npos) break;
            input.erase(0, end + 4);
            std::size_t sent = 0;
            while (sent < sizeof(RESPONSE) - 1) {
                const int count = send(socket, RESPONSE + sent, static_cast<int>(sizeof(RESPONSE) - 1 - sent), 0);
                if (count <= 0) { closesocket(socket); return; }
                sent += static_cast<std::size_t>(count);
            }
        }
    }
    closesocket(socket);
}

int main() {
    WSADATA data{};
    if (WSAStartup(MAKEWORD(2, 2), &data) != 0) return 1;
    SOCKET listener = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    sockaddr_in address{};
    address.sin_family = AF_INET;
    address.sin_port = htons(38080);
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(listener, reinterpret_cast<sockaddr*>(&address), sizeof(address)) == SOCKET_ERROR) return 2;
    if (listen(listener, SOMAXCONN) == SOCKET_ERROR) return 3;
    for (;;) {
        SOCKET client = accept(listener, nullptr, nullptr);
        if (client != INVALID_SOCKET) std::thread(serve, client).detach();
    }
}
