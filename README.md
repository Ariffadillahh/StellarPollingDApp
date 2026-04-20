# Stellar Polling DApp

**Stellar Polling DApp** - Blockchain-Based Decentralized Voting and Polling System

## Project Description

Stellar Polling DApp is a decentralized smart contract application built on the Stellar blockchain using the Soroban SDK. It provides a secure, transparent, and tamper-proof platform for creating and managing polls directly on-chain.

By leveraging blockchain technology, every vote is permanently recorded and cannot be altered, ensuring trust and eliminating centralized manipulation.

The system allows users to create polls, cast votes securely, retrieve real-time results, and manage poll data directly from the blockchain. Each poll is uniquely identified and stored within the contract's instance storage, ensuring data persistence and reliability.

## Project Vision

Our vision is to improve digital governance and decentralized decision-making by:

- **Ensuring Neutrality**: Eliminating centralized control so that no authority can manipulate poll results  
- **Enhancing Transparency**: Making all voting transactions publicly verifiable on the blockchain  
- **Empowering Sovereign Participation**: Allowing users to interact using their own wallet identities  
- **Providing Cost Efficiency**: Leveraging Stellar’s low transaction fees for scalable and accessible usage  
- **Building Trustless Systems**: Ensuring data integrity through smart contract logic rather than centralized systems  

We envision a future where voting systems are decentralized, transparent, and fully controlled by users without reliance on intermediaries.

## Key Features

### Poll Creation

- Create polls with custom titles  
- Automatically generate unique poll IDs using PRNG  
- Initialize vote counts to zero  
- Persistent storage on the Stellar blockchain  

### Real-Time Data Retrieval

- Retrieve all polls in a single call  
- View vote counts (option A and B) instantly  
- Structured data for easy frontend integration  
- Real-time synchronization with blockchain state  

### Decentralized Voting

- Cast votes using unique poll IDs  
- Vote counts are updated directly on-chain  
- Poll data remains immutable while vote counts increase  
- Secure and trustless voting mechanism  

### Poll Management

- Delete polls using their unique ID  
- Efficient storage cleanup  
- Immediate update of poll list after deletion  
- Optimized storage usage to reduce network costs  

### Stellar Network Integration

- Utilizes Stellar’s high-speed and low-cost infrastructure  
- Built using Soroban Smart Contract SDK  
- Scalable for multiple polls and users  
- Compatible with other Stellar-based applications  

## Contract Details

- Network: Stellar Testnet  
- Contract ID: CDDB2UTJGZ5EMIFD375LSMVO66ZKI3HG2TBZUDRP3OBIUOPFDTQLE5PU  
- Language: Rust  
- SDK: Soroban Smart Contract SDK  

## Technical Requirements

- Soroban SDK  
- Rust programming language  
- Stellar blockchain network  

## Getting Started
Deploy the smart contract to Stellar’s Soroban network and interact with it using the main functions:

- `create_vote(title: String)` - Create a new poll  
- `get_polls()` - Retrieve all polls and results  
- `vote(id: u64, option: u32)` - Cast a vote (1 = A, 2 = B)  
- `delete_vote(id: u64)` - Delete a poll  

## Testnet
![Execution StellarNet](testnet.png)

### Create a Poll