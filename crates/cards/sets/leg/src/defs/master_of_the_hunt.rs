use crate::helpers::*;
use crate::ids::MASTER_OF_THE_HUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Master of the Hunt: {2}{G}{G}: Create a 1/1 green Wolf creature token named Wolves of the Hunt. It has "bands with other creatures named Wolves of the Hunt." (Any creatures named Wolves of the Hunt can attack in a band as long as at least one has "bands with other creatures named Wolves of the Hunt." Bands are blocked as a group. If at least two creatures named Wolves of the Hunt you control, one of which has "bands with other creatures named Wolves of the Hunt," are blocking or being blocked by the same creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    // Scryfall has no Wolves of the Hunt token card.
    let wolves =
        CardDefinition::creature_token("Wolves of the Hunt", &[Color::Green], &["Wolf"], 1, 1)
            .with_ability(Ability::bands_with_other(
                ObjectFilter::creature().named("Wolves of the Hunt"),
            ));
    CardDefinition::creature(MASTER_OF_THE_HUNT, "Master of the Hunt", "{2}{G}{G}", &["Human"], 2, 2).with_ability(Ability::activated(vec![mana("{2}{G}{G}")], vec![], Effect::create_tokens(wolves, 1)).with_text("{2}{G}{G}: Create a 1/1 green Wolf creature token named Wolves of the Hunt. It has \"bands with other creatures named Wolves of the Hunt.\""))
}
