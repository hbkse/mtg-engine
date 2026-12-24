use crate::ids::MALFEGOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Malfegor: Flying
// When Malfegor enters, discard your hand. Each opponent sacrifices a creature of their choice for each card discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MALFEGOR, "Malfegor", "{2}{B}{B}{R}{R}", &["Demon", "Dragon"], 6, 6)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                }.named("discarded"),
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::named("discarded"),
                },
            ]))
            .with_text("When Malfegor enters, discard your hand. Each opponent sacrifices a creature of their choice for each card discarded this way."),
        )
}
