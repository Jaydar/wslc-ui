use leptos::prelude::*;
use thaw::*;

#[component]
pub fn VolumesView() -> impl IntoView {
    let search = RwSignal::new(String::new());

    view! {
        <Flex vertical=true>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::FlexStart>
                <Flex vertical=true>
                    <Text tag=TextTag::H1>"Volumes"</Text>
                    <Text tag=TextTag::P>"Persistent storage used by local workloads."</Text>
                </Flex>
                <Button appearance=ButtonAppearance::Primary>"Create"</Button>
            </Flex>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::Center>
                <Input value=search placeholder="Search volumes" input_type=InputType::Search />
                <Button>"Refresh"</Button>
            </Flex>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell>"Name"</TableHeaderCell>
                        <TableHeaderCell>"State"</TableHeaderCell>
                        <TableHeaderCell>"Driver"</TableHeaderCell>
                        <TableHeaderCell>"Size"</TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"wslc-data"</Text></TableCell>
                        <TableCell>"In use"</TableCell>
                        <TableCell>"local"</TableCell>
                        <TableCell>"1.2 GB"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"pgdata"</Text></TableCell>
                        <TableCell>"In use"</TableCell>
                        <TableCell>"local"</TableCell>
                        <TableCell>"849 MB"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"cache-store"</Text></TableCell>
                        <TableCell>"Unused"</TableCell>
                        <TableCell>"local"</TableCell>
                        <TableCell>"96 MB"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </Flex>
    }
}
