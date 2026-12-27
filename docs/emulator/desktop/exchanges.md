<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Read the bytes for each applet

Start with **Source** in [Events](events.md). The same status bytes
can mean different things on different interfaces. FIDO can use HID or
a card connection. OTP has a card applet and a separate HID interface.

<div data-cases="Which source is selected?">

| Source | Sample | Read it | Find it again |
| --- | --- | --- | --- |
| CTAPHID | `90 00 …` | At the **start** of a CBOR response, `90` identifies the command and `00` means CTAP success. | Search for [GetInfo](#ctaphid-and-fido) and open **CBOR diagnostic**. |
| CCID | `… 90 00` | At the **end** of the APDU, `90 00` is the success status word. Read the preceding data separately. | Select [PIV](#ccid-and-card-applications) and match SELECT **#9** to its reply **#10**. |
| OTP HID | `#42 · OTP 40` | The client finished reading the 29-byte configuration reply. There is no APDU status word on this interface. | Search for [Read configuration](#otp-hid) and pair it with request **#41**. |

</div>

Select a row to compare the decoded operation with **Raw · hex** and
**Response · hex**. The inspector joins packets and drops transport
padding. Some fields are masked. If all you see is a command number
and a length, check the status before assuming the key supports it.

In a live session, **JSON** shows the event after masking. **Hex**
shows the bytes the inspector retained. **Base64URL** requires a
complete unmasked message. **HID frames** splits a visible CTAPHID
payload by report capacity. It cannot recover original USB packets
or padding. **CBOR diagnostic** shows the complete visible body when
available. A masked operation can show a labeled summary of public
fields. A saved report keeps the event metadata only.

<details>
<summary>Smart card traffic in Timeline</summary>

[![CCID exchanges for PIV, OpenPGP and OATH with a selected OATH response](../../images/emulator/timeline-ccid.png)](../../images/emulator/timeline-ccid.png)

</details>

## CTAPHID and FIDO

Search for `GetInfo`. You can usually find it near the start of a
[registration](../first-key.md). You can also [read the capabilities
directly](../integrations.md#read-fido-capabilities).

Choose **CTAPHID log**, select a `GetInfo` response and open
**CBOR diagnostic**. Here only the public fields are visible.
Choose **Details** to compare request and response.

<details>
<summary>Decoded GetInfo in Timeline</summary>

[![CTAPHID log with the public GetInfo fields in CBOR diagnostic notation](../../images/emulator/timeline-cbor.png)](../../images/emulator/timeline-cbor.png)

</details>

In Workbench, expand the inspector and select the same reply in
**Events**. Under **Details**, compare the advertised algorithms
and the lists of enabled and disabled options.

<details>
<summary>GetInfo response fields</summary>

[![GetInfo replies with versions, algorithm IDs, extensions and separate enabled and disabled options](../../images/emulator/info.png)](../../images/emulator/info.png)

</details>

Expand **Limits, PIN policy and other capabilities**. If an algorithm
is missing from a registration, compare this reply with the algorithms
in the site's `MakeCredential` request. The key advertises its
capabilities in one exchange and the client offers its choices in the
other.

| Operation | Read the request | Check the reply |
| --- | --- | --- |
| INIT, PING | Channel and command | Channel initialization or echoed length. A keepalive only reports progress |
| GetInfo (`04`) | No site parameters | Versions, transports, algorithms, options, extensions and message limits |
| MakeCredential (`01`) | RP ID, algorithms, verification and extensions | CTAP status, attestation format and authenticator flags where decoded |
| GetAssertion (`02`) | RP ID, allowed credential count, UP and UV | [Status, signature size, counter and flags](events.md#after-confirm) |
| GetNextAssertion (`08`) | Find the preceding GetAssertion for the site and options | Check the next assertion against the same sign-in |
| ClientPIN (`06`) | Operation and length. Protected fields stay hidden | [`31` means incorrect PIN](../../images/emulator/invalid-pin.png). Check remaining retries before another attempt |
| Reset, BioEnrollment, CredentialManagement, Selection, LargeBlobs, Config | Command name or numeric CBOR operation | Check for success or an unsupported command |
| U2F via MSG | APDU header, instruction and length | Check the status word and let the U2F client validate the result |

## CCID and card applications

Open **Workbench → Events**, choose **CCID** in **All events** and
search for `PIV`. Select the **SELECT** reply first. Check for `9000`
before interpreting the next instruction. Clear the filters to see
the preceding USB and card power events.

Here **#9** selects PIV, **#10** returns `9000`, **#11** asks for the
version and **#12** returns it. The inspector pairs each reply with
the request that produced it.

<details>
<summary>PIV selection and version reply</summary>

[![PIV SELECT and Read version exchanges. Reply 12 contains three version bytes and two status bytes](../../images/emulator/piv.png)](../../images/emulator/piv.png)

</details>

Read **CLA INS P1 P2** from left to right.

- **#9** begins with `00 A4 04 00`. The next byte, `09`, gives the
  length of the application identifier (AID). The nine bytes
  `A0 00 00 03 08 00 00 10 00` select PIV.
- **#11** is `00 FD 00 00 00`. Here `FD` is the instruction. The last
  `00` requests up to 256 bytes in this short APDU. The key returned
  five bytes, three for firmware **5.8.0** and two for `9000`.

### Compare the applets

The captures use a blank Native key and an isolated USB/IP client.
Open an applet name to see its request and reply. The middle column
shows two commands in order. The first selects the applet. The
second reads from it.

| Applet | SELECT, then command (hex) | Decoded reply |
| --- | --- | --- |
| [OpenPGP](../../images/emulator/openpgp-aid.png) | `00A4040006D2760001240100`<br>`00CA004F00` | GET DATA for `004F` reports OpenPGP 3.4 |
| [PIV](../../images/emulator/piv.png) | `00A4040009A0000003080000100000`<br>`00FD000000` | Firmware 5.8.0 |
| [Management](../../images/emulator/management-config.png) | `00A4040008A00000052747111700`<br>`001D000000` | Supported and enabled USB applications both read `0x023B` |
| [OTP](../../images/emulator/otp-status.png) | `00A4040008A00000052720010100`<br>`0003000000` | Both slots are empty |
| [OATH](../../images/emulator/oath-empty.png) | `00A4040008A00000052721010100`<br>`00A400010A74080000000000000000` | CALCULATE ALL returns zero codes |
| [Vendor](../../images/emulator/vendor-led.png) | `00A4040005F00000000100`<br>`0011000000` | LED settings for boot, idle, processing and touch |
| [Rescue](../../images/emulator/rescue-config.png) | `00A4040008A0583FC19B7E4F2100`<br>`801E010000` | Options `0x0000`, USB interfaces `0x1F` |
| [FIDO](../../images/emulator/continuation.png) | `00A4040008A0000006472F000100`<br>`801000000104` | GetInfo continues across three replies |

If SELECT failed, check the AID and [enabled applications](../reference/profile.md).
A unique prefix can identify an applet. An unknown or ambiguous AID
clears the selection. For a check through the system reader, use
[PC/SC](../integrations.md).

<details>
<summary>Empty OATH response</summary>

[![OATH CALCULATE ALL returns only the two status bytes 9000. Codes returned is zero](../../images/emulator/oath-empty.png)](../../images/emulator/oath-empty.png)

</details>

Here **#24** is a complete reply. The OATH store is empty, so the two
status bytes are all the client gets. A reply with `61xx` means
something different.

### Follow a split GetInfo reply

[![GetInfo request 35 and two GET RESPONSE commands contribute 256, 256 and 62 bytes to one CTAP reply](../../images/emulator/card-chain.svg)](../../images/emulator/card-chain.svg)

1. **#36** ends in `61 00`. The client asks for another block with
   GET RESPONSE and a short length of `00`.
2. **#38** ends in `61 3E`. The client asks for the remaining `0x3E`
   bytes (62 decimal).
3. **#40** ends in `90 00`. Remove the two status bytes from **each**
   reply and you have 574 bytes. The first is the CTAP status, `00`.
   The rest is the GetInfo map.

<details>
<summary>Search results for request 35</summary>

[![Searching for #35 leaves four matching rows. The last response shows the assembled 574 bytes and the decoded GetInfo fields](../../images/emulator/card-origin.png)](../../images/emulator/card-origin.png)

</details>

Search for `#35` and select **#40**. Its `request_seq` is **39**, the
last GET RESPONSE. Its `origin_seq` is **35**, the GetInfo command.
That explains why the filter keeps **#36**, **#38** and **#40**.
Scroll down in **Details** to see **Assembled bytes**. Expand
**Assembled CTAP · hex** for the joined reply. Clear the number
filter to see [both GET RESPONSE commands](../../images/emulator/continuation.png)
in the stream.

## OTP HID

In **Timeline → OTP HID**, select a row to compare both directions.
This capture shows a serial number request. To inspect the configuration
instead, open **Events** in Workbench and look for **OTP · Read configuration**
with **OTP HID** in the **Source** column.

<details>
<summary>OTP HID serial exchange</summary>

[![OTP HID serial request and response in Timeline](../../images/emulator/timeline-otp.png)](../../images/emulator/timeline-otp.png)

</details>

<details>
<summary>OTP configuration exchange</summary>

[![OTP HID configuration command 13 in request 41 and the completed 29-byte response 42](../../images/emulator/otp.png)](../../images/emulator/otp.png)

</details>

In **#41**, the host sent HID command `13`. **#42** ends the exchange
with **OTP 40**. Its 29 bytes report firmware **5.8.0** and the same
application masks as [Management](../../images/emulator/management-config.png).
For slot status, see the separate [OTP over CCID](../../images/emulator/otp-status.png)
exchange. A successful card reply ends in `90 00`.

If the command is missing, check that the host sent a complete frame
with a valid CRC. If the reply is missing, check that it fetched the
feature reports through the final packet. The inspector omits programming
data, challenges, codes and keyboard output. See
[isolated keyboard tests](../integrations.md) for the keystroke path.
