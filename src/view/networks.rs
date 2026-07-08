use leptos::prelude::*;
use thaw::*;

#[component]
pub fn NetworksView() -> impl IntoView {
    let search = RwSignal::new(String::new());

    view! {
        <Flex vertical=true>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::FlexStart>
                <Flex vertical=true>
                    <Text tag=TextTag::H1>"Networks"</Text>
                    <Text tag=TextTag::P>"Bridge and host connectivity across containers."</Text>
                </Flex>
                <Button appearance=ButtonAppearance::Primary>"Create"</Button>
            </Flex>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::Center>
                <Input value=search placeholder="Search networks" input_type=InputType::Search />
                <Button>"Refresh"</Button>
            </Flex>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell>"Name"</TableHeaderCell>
                        <TableHeaderCell>"Type"</TableHeaderCell>
                        <TableHeaderCell>"Subnet"</TableHeaderCell>
                        <TableHeaderCell>"Containers"</TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"bridge"</Text></TableCell>
                        <TableCell>"Default"</TableCell>
                        <TableCell>"172.17.0.0/16"</TableCell>
                        <TableCell>"3 containers"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"host"</Text></TableCell>
                        <TableCell>"System"</TableCell>
                        <TableCell>"host"</TableCell>
                        <TableCell>"0 containers"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"wslc-net"</Text></TableCell>
                        <TableCell>"Custom"</TableCell>
                        <TableCell>"172.22.0.0/16"</TableCell>
                        <TableCell>"2 containers"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </Flex>
    }
}
