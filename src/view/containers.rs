use leptos::prelude::*;
use thaw::*;

#[component]
pub fn ContainersView() -> impl IntoView {
    let search = RwSignal::new(String::new());

    view! {
        <Flex vertical=true>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::FlexStart>
                <Flex vertical=true>
                    <Text tag=TextTag::H1>"Containers"</Text>
                    <Text tag=TextTag::P>"Runtime status, published ports, and container health."</Text>
                </Flex>
                <Button appearance=ButtonAppearance::Primary>"Create"</Button>
            </Flex>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::Center>
                <Input value=search placeholder="Search containers" input_type=InputType::Search />
                <Button>"Refresh"</Button>
            </Flex>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell>"Name"</TableHeaderCell>
                        <TableHeaderCell>"State"</TableHeaderCell>
                        <TableHeaderCell>"Details"</TableHeaderCell>
                        <TableHeaderCell>"Updated"</TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"wslc-api"</Text></TableCell>
                        <TableCell>"Running"</TableCell>
                        <TableCell>"0.0.0.0:8080->8080/tcp"</TableCell>
                        <TableCell>"2 minutes ago"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"postgres-dev"</Text></TableCell>
                        <TableCell>"Running"</TableCell>
                        <TableCell>"5432/tcp"</TableCell>
                        <TableCell>"18 minutes ago"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"redis-cache"</Text></TableCell>
                        <TableCell>"Exited"</TableCell>
                        <TableCell>"6379/tcp"</TableCell>
                        <TableCell>"Yesterday"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </Flex>
    }
}
