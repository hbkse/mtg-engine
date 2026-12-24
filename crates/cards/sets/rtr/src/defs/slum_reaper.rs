use crate::ids::SLUM_REAPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slum Reaper: When this creature enters, each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLUM_REAPER, "Slum Reaper", "{3}{B}", &["Horror"], 4, 2).with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::creature().controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::sacrifice_by(
                Objects::Matching(ObjectFilter::creature().among(Objects::named("chosen"))),
                PlayerRef::EachPlayer,
            ),
        ]))
        .with_text("When this creature enters, each player sacrifices a creature of their choice."),
    )
}
