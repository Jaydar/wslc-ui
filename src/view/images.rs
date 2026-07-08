use leptos::prelude::*;
use thaw::*;

#[component]
pub fn ImagesView() -> impl IntoView {
    let search = RwSignal::new(String::new());

    view! {
        <Flex vertical=true>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::FlexStart>
                <Flex vertical=true>
                    <Text tag=TextTag::H1>"Images"</Text>
                    <Text tag=TextTag::P>"Local image cache and repository metadata."</Text>
                </Flex>
                <Button appearance=ButtonAppearance::Primary>"Pull"</Button>
            </Flex>
            <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::Center>
                <Input value=search placeholder="Search images" input_type=InputType::Search />
                <Button>"Refresh"</Button>
            </Flex>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell>"Repository"</TableHeaderCell>
                        <TableHeaderCell>"Tag"</TableHeaderCell>
                        <TableHeaderCell>"Size"</TableHeaderCell>
                        <TableHeaderCell>"Updated"</TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"wslc/api"</Text></TableCell>
                        <TableCell>"latest"</TableCell>
                        <TableCell>"246 MB"</TableCell>
                        <TableCell>"Today"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"postgres"</Text></TableCell>
                        <TableCell>"16-alpine"</TableCell>
                        <TableCell>"275 MB"</TableCell>
                        <TableCell>"3 days ago"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell><Text tag=TextTag::Strong>"redis"</Text></TableCell>
                        <TableCell>"7-alpine"</TableCell>
                        <TableCell>"41 MB"</TableCell>
                        <TableCell>"1 week ago"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </Flex>
    }
}
