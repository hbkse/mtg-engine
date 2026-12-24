use crate::ids::SUSURIAN_DIRGECRAFT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Susurian Dirgecraft: When this Spacecraft enters, each opponent sacrifices a nontoken creature of their choice.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUSURIAN_DIRGECRAFT, "Susurian Dirgecraft", "{4}{B}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().token(false),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this Spacecraft enters, each opponent sacrifices a nontoken creature of their choice."),
        )
        .with_ability(Ability::station())
        .station_symbol(7, vec![Ability::Keyword(Keyword::Flying)], true)
}
