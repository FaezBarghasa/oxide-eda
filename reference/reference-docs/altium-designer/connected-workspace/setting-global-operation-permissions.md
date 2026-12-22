# Setting Global Operation Permissions for a Workspace

_Source: https://www.altium.com/documentation/altium-designer/connected-workspace/setting-global-operation-permissions_

The connected Workspace used to store your design content facilitates the definition and management of global operation permissions for the Workspace. Accessible by Workspace Administrators only, permissions across the spectrum of day-to-day global-level Workspace operations can be set up for all Workspace users in one convenient location. So, while Administrators continue to enjoy full permissions for all types of operations, they can quickly configure permissions for collaborators, owners, specific groups, and specific users.
This feature relates to global-level Workspace operations only. It complements but does not control access permissions at the folder, Item, and Item Revision levels. For more information on these areas of permissions, see [Controlling Access to Workspace Content](/documentation/altium-designer/connected-workspace/controlling-content-access) .
## Access
Permissions are defined and managed from within Altium Designer, using the *Edit Operation Permissions* dialog. Access to this dialog is made from the [Data Management – Servers page](/documentation/altium-designer/preferences/data-management#servers) of the *Preferences* dialog. For the active Workspace whose permissions you wish to browse/modify, click the **Properties** control at the right-hand side, and choose the **Operations** command from the associated menu. Alternatively, right-click the active Workspace's entry and select the **Properties » Operations** command from the context menu.
[![Setup global operating permissions for your connected Workspace through the Edit Operation Permissions dialog – accessed as part of your Altium Designer preferences.](../../../reference-pics/WS_OP_Access.webp?s28592d1791377399816)](../../../reference-pics/WS_OP_Access.webp?s28592d1791377399816)
Setup global operating permissions for your connected Workspace through the *Edit Operation Permissions* dialog – accessed as part of your Altium Designer preferences.
## Managing Operational Permissions
Permissions for Workspace operations can be assigned to the following entities (where applicable):
![](../../../reference-pics/Dlg_EditOperationPermissions_Icn_WSMembers.webp?s150d1791378445052) Workspace Members (all users within your organization who have access to your Workspace and/or its associated technologies).
![](../../../reference-pics/Dlg_EditOperationPermissions_Icn_User.webp?s150d1791378511644) Owner (for released data, this is the person who created the initial Item).
![](../../../reference-pics/Dlg_EditOperationPermissions_Icn_Collaborator.webp?s600d1791378558448) Collaborator (this is a user who has edit rights for an Item/Revision).
![](../../../reference-pics/Dlg_EditOperationPermissions_Icn_Group.webp?s188d1791378620700) Specific user-defined group.
![](../../../reference-pics/Dlg_EditOperationPermissions_Icn_User.webp?s150d1791378638991) Specific user.
Management of users, as well as defined groups, is performed using the Workspace's browser-based interface. This can be done from an external browser. For detailed information, read about *Managing your Workspace Membership* ( [Altium 365 Workspace](/documentation/altium-365/managing-workspace-membership) , [Enterprise Server Workspace](/documentation/enterprise-server/managing-users-groups) ).
To add a new entity (assign permissions) for a particular Workspace operation:
1. Select the operation in the left-hand region of the dialog.
2. Click the ![](../../../reference-pics/WS_Dlg_ShareForFolder_Btn_Add.webp?s418d1791379112915) button and choose the required entity from the associated menu.
When adding a specific user ( **Add User** ) or group ( **Add Role** ), use the relevant dialog – *Search for Users* or *Search for Role* – to search for the required entity from all those currently defined for the Workspace. A user will be listed in terms of their Username and Email (if defined). If the user added is actually you (by virtue of being signed into the Workspace), the suffix `- You` will be added.
To remove an entity (remove permissions) for a particular Workspace operation:
1. Select the operation in the left-hand region of the dialog.
2. Select the entity in the right-hand region of the dialog.
3. Click the ![](../../../reference-pics/Dlg_EditOperationPermissions_Btn_Remove.webp?s370d1791379211551) button.
The Administrators group cannot be removed from any operation. Administrators always have full access rights and permissions.
Note that while permission lists are dynamically updated as you add and/or remove entities, changes made will not take effect until the **Apply** or **OK** buttons are clicked. If you click **Cancel** , all changes made since entering the dialog will be lost.
**Add** and **Remove** controls can also be found on the right-click context menus for both regions of the dialog.
![Example permissions defined for the operation involving release into a Workspace component](../../../reference-pics/WS_OP_ReleaseComponentEx.webp?s16798d1791379625316)
Example permissions defined for the operation involving release into a Workspace component
## Available Operation Permissions
Operations available in the *Edit Operation Permissions* dialog are listed and described below.
**Top Level Folder Creation** – entities with this operation permission assigned can add new top-level folders into the Workspace folder structure from the *Explorer* panel ( [learn more](/documentation/altium-designer/connected-workspace/organizing) ).
**Task Management** – entities with this operation permission assigned can manage [tasks based on workflow processes](/documentation/altium-designer/interactive-process-workflows) .
**Workspace Advanced Controls** – this group of operation permissions determines which entities can perform advanced operation with the Workspace content.
 
 
*
*
E
x
t
e
r
n
a
l
 
s
h
a
r
i
n
g
 
c
o
n
t
r
o
l
s
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
s
h
a
r
e
 
d
e
s
i
g
n
 
p
r
o
j
e
c
t
s
 
w
i
t
h
 
e
x
t
e
r
n
a
l
 
u
s
e
r
s
 
(
t
h
o
s
e
 
w
h
o
 
a
r
e
 
n
o
t
 
m
e
m
b
e
r
s
 
o
f
 
t
h
e
 
W
o
r
k
s
p
a
c
e
)
 
f
r
o
m
 
t
h
e
 
[
S
h
a
r
e
 
d
i
a
l
o
g
 
w
i
t
h
i
n
 
A
l
t
i
u
m
 
D
e
s
i
g
n
e
r
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
s
h
a
r
i
n
g
-
d
e
s
i
g
n
#
s
h
a
r
i
n
g
_
w
i
t
h
_
a
_
n
o
n
_
t
e
a
m
_
m
e
m
b
e
r
)
 
a
n
d
 
f
r
o
m
 
t
h
e
 
[
W
o
r
k
s
p
a
c
e
'
s
 
b
r
o
w
s
e
r
-
b
a
s
e
d
 
i
n
t
e
r
f
a
c
e
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
3
6
5
/
w
o
r
k
s
p
a
c
e
-
p
r
o
j
e
c
t
s
#
s
h
a
r
i
n
g
_
w
i
t
h
_
e
x
t
e
r
n
a
l
_
u
s
e
r
s
)
 
.
**Component Types** – this group of operation permissions determines which entities can perform various actions on the list of [component types](/documentation/altium-designer/components-libraries/component-types) .
 
 
*
*
A
d
d
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
a
d
d
 
n
e
w
 
c
o
m
p
o
n
e
n
t
 
t
y
p
e
s
.
 
 
*
*
E
d
i
t
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
e
d
i
t
 
e
x
i
s
t
i
n
g
 
c
o
m
p
o
n
e
n
t
 
t
y
p
e
s
.
 
 
*
*
D
e
l
e
t
e
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
r
e
m
o
v
e
 
e
x
i
s
t
i
n
g
 
c
o
m
p
o
n
e
n
t
 
t
y
p
e
s
.
**Lifecycle definitions** – this group of operation permissions determines which entities can perform various actions on [lifecycle definitions](/documentation/altium-designer/connected-workspace/defining-lifecycle-definitions) .
 
 
*
*
A
d
d
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
a
d
d
 
n
e
w
 
l
i
f
e
c
y
c
l
e
 
d
e
f
i
n
i
t
i
o
n
s
.
 
 
*
*
E
d
i
t
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
e
d
i
t
 
e
x
i
s
t
i
n
g
 
l
i
f
e
c
y
c
l
e
 
d
e
f
i
n
i
t
i
o
n
s
.
 
 
*
*
D
e
l
e
t
e
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
r
e
m
o
v
e
 
e
x
i
s
t
i
n
g
 
l
i
f
e
c
y
c
l
e
 
d
e
f
i
n
i
t
i
o
n
s
.
**Library** – this group of operation permissions determines which entities can perform various actions on the Workspace library components.
 
 
*
*
M
o
v
e
 
r
e
v
i
s
i
o
n
 
b
e
t
w
e
e
n
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
e
s
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
p
e
r
f
o
r
m
 
s
t
a
t
e
 
t
r
a
n
s
i
t
i
o
n
s
,
 
f
o
r
 
t
h
e
 
e
n
t
i
r
e
 
r
a
n
g
e
 
o
f
 
d
e
f
i
n
e
d
 
t
r
a
n
s
i
t
i
o
n
s
 
a
c
r
o
s
s
 
a
l
l
 
d
e
f
i
n
e
d
 
l
i
f
e
c
y
c
l
e
 
d
e
f
i
n
i
t
i
o
n
s
 
(
 
[
l
e
a
r
n
 
m
o
r
e
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
/
d
e
f
i
n
i
n
g
-
l
i
f
e
c
y
c
l
e
-
d
e
f
i
n
i
t
i
o
n
s
#
c
o
n
t
r
o
l
l
i
n
g
_
t
r
a
n
s
i
t
i
o
n
s
_
b
e
t
w
e
e
n
_
l
i
f
e
c
y
c
l
e
_
s
t
a
t
e
s
)
 
)
.
 
 
*
*
P
a
r
t
 
C
h
o
i
c
e
 
M
a
n
a
g
e
m
e
n
t
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
m
a
n
a
g
e
 
p
a
r
t
 
c
h
o
i
c
e
s
 
o
f
 
W
o
r
k
s
p
a
c
e
 
l
i
b
r
a
r
y
 
c
o
m
p
o
n
e
n
t
s
 
(
 
[
l
e
a
r
n
 
m
o
r
e
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
m
p
o
n
e
n
t
s
-
l
i
b
r
a
r
i
e
s
/
a
d
d
i
n
g
-
s
u
p
p
l
y
-
c
h
a
i
n
-
i
n
f
o
r
m
a
t
i
o
n
-
c
o
m
p
o
n
e
n
t
#
m
a
n
a
g
i
n
g
_
t
h
e
_
p
a
r
t
_
c
h
o
i
c
e
s
)
 
)
.
 
 
*
*
A
l
l
o
w
 
t
o
 
s
k
i
p
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
e
 
c
h
a
n
g
e
 
f
o
r
 
n
e
w
 
r
e
v
i
s
i
o
n
s
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
p
r
e
s
e
r
v
e
 
t
h
e
 
c
u
r
r
e
n
t
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
e
 
o
f
 
a
 
c
o
m
p
o
n
e
n
t
 
w
h
e
n
 
s
a
v
i
n
g
 
t
h
e
 
e
d
i
t
e
d
 
c
o
m
p
o
n
e
n
t
 
o
r
 
a
 
d
o
m
a
i
n
 
m
o
d
e
l
 
l
i
n
k
e
d
 
t
o
 
i
t
 
(
 
[
l
e
a
r
n
 
m
o
r
e
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
/
i
t
e
m
s
/
c
r
e
a
t
i
n
g
-
e
d
i
t
i
n
g
-
c
o
n
t
e
n
t
#
c
r
e
a
t
i
n
g
_
e
d
i
t
i
n
g
_
c
o
n
t
e
n
t
_
d
i
r
e
c
t
l
y
_
t
h
r
o
u
g
h
_
a
_
w
o
r
k
s
p
a
c
e
)
 
)
.
 
 
*
*
P
a
i
d
 
P
a
r
t
 
I
n
f
o
*
*
 
–
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
i
s
 
o
n
l
y
 
a
v
a
i
l
a
b
l
e
 
w
h
e
n
 
t
h
e
 
[
S
i
l
i
c
o
n
E
x
p
e
r
t
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
m
p
o
n
e
n
t
s
-
l
i
b
r
a
r
i
e
s
/
p
u
l
l
i
n
g
-
s
i
l
i
c
o
n
e
x
p
e
r
t
-
p
a
r
t
-
d
a
t
a
)
 
o
r
 
[
Z
2
D
a
t
a
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
m
p
o
n
e
n
t
s
-
l
i
b
r
a
r
i
e
s
/
p
u
l
l
i
n
g
-
z
2
d
a
t
a
-
p
a
r
t
-
d
a
t
a
)
 
i
n
t
e
g
r
a
t
i
o
n
 
f
u
n
c
t
i
o
n
a
l
i
t
y
 
i
s
 
a
v
a
i
l
a
b
l
e
.
 
E
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
p
u
l
l
 
p
a
r
t
 
d
a
t
a
 
f
r
o
m
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
s
o
u
r
c
e
.
**Delete Released** – this group of operation permissions determines which entities can perform removal of Items and Item-Revisions released to the Workspace.
 
 
*
*
D
e
l
e
t
e
 
r
e
v
i
s
i
o
n
s
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
r
e
m
o
v
e
 
e
x
i
s
t
i
n
g
 
I
t
e
m
-
R
e
v
i
s
i
o
n
s
.
 
T
h
i
s
 
c
a
n
 
b
e
 
d
o
n
e
 
f
r
o
m
 
t
h
e
 
[
E
x
p
l
o
r
e
r
 
p
a
n
e
l
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
#
e
x
p
l
o
r
e
r
_
p
a
n
e
l
)
 
(
w
h
e
n
 
b
r
o
w
s
i
n
g
 
a
n
 
I
t
e
m
 
o
n
 
t
h
e
 
*
*
L
i
f
e
c
y
c
l
e
*
*
 
a
s
p
e
c
t
 
v
i
e
w
)
 
o
r
 
f
r
o
m
 
t
h
e
 
I
t
e
m
'
s
 
[
d
e
t
a
i
l
e
d
 
v
i
e
w
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
/
i
t
e
m
s
/
a
c
c
e
s
s
i
n
g
-
d
e
t
a
i
l
e
d
-
v
i
e
w
)
 
b
y
 
r
i
g
h
t
-
c
l
i
c
k
i
n
g
 
a
 
t
i
l
e
 
f
o
r
 
a
 
r
e
v
i
s
i
o
n
 
a
n
d
 
s
e
l
e
c
t
i
n
g
 
t
h
e
 
*
*
D
e
l
e
t
e
 
R
e
v
i
s
i
o
n
*
*
 
c
o
m
m
a
n
d
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
 
 
*
*
D
e
l
e
t
e
 
i
t
e
m
s
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
p
e
r
m
a
n
e
n
t
l
y
 
r
e
m
o
v
e
 
I
t
e
m
s
 
f
r
o
m
 
t
h
e
 
W
o
r
k
s
p
a
c
e
'
s
 
*
*
T
r
a
s
h
*
*
 
,
 
i
.
e
.
,
 
I
t
e
m
s
 
t
h
a
t
 
h
a
v
e
 
b
e
e
n
 
[
s
o
f
t
 
d
e
l
e
t
e
d
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
/
o
r
g
a
n
i
z
i
n
g
#
s
o
f
t
_
d
e
l
e
t
i
o
n
)
 
p
r
e
v
i
o
u
s
l
y
.
 
A
n
 
I
t
e
m
 
c
a
n
 
b
e
 
s
o
f
t
 
d
e
l
e
t
e
d
 
p
r
o
v
i
d
e
d
 
b
y
 
a
n
y
o
n
e
 
w
h
o
 
h
a
s
 
e
d
i
t
i
n
g
 
r
i
g
h
t
s
 
f
o
r
 
t
h
i
s
 
i
t
e
m
.
**Revision naming schemes** – this group of operation permissions determines which entities can perform various actions on [revision naming schemes](/documentation/altium-designer/connected-workspace/defining-naming-schemes) .
 
 
*
*
A
d
d
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
a
d
d
 
n
e
w
 
r
e
v
i
s
i
o
n
 
n
a
m
i
n
g
 
s
c
h
e
m
e
s
.
 
 
*
*
E
d
i
t
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
e
d
i
t
 
e
x
i
s
t
i
n
g
 
r
e
v
i
s
i
o
n
 
n
a
m
i
n
g
 
s
c
h
e
m
e
s
.
 
 
*
*
D
e
l
e
t
e
*
*
 
–
 
e
n
t
i
t
i
e
s
 
w
i
t
h
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
p
e
r
m
i
s
s
i
o
n
 
a
s
s
i
g
n
e
d
 
c
a
n
 
r
e
m
o
v
e
 
e
x
i
s
t
i
n
g
 
r
e
v
i
s
i
o
n
 
n
a
m
i
n
g
 
s
c
h
e
m
e
s
.
**Release** – this group of operation permissions determines which entities can release (save) new Item-Revisions to the Workspace. Configure release operation permission for each [content type](/documentation/altium-designer/connected-workspace/items#supported_content_types) available in the connected Workspace.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.