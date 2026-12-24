use crate::ids::HARSH_MERCY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harsh Mercy: Each player chooses a creature type. Destroy all creatures that aren't of a type chosen this way. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARSH_MERCY, "Harsh Mercy", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: each player in turn order chooses.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::ChooseCreatureType),
                }),
            },
            Effect::destroy_no_regeneration(Objects::Matching(
                ObjectFilter::creature().except(ObjectFilter::creature().type_chosen_this_way()),
            )),
        ]),
    )
}
