use crate::helpers::*;
use crate::ids::BUTCHER_OF_MALAKIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Butcher of Malakir: Flying
// Whenever this creature or another creature you control dies, each opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BUTCHER_OF_MALAKIR, "Butcher of Malakir", "{5}{B}{B}", &["Vampire", "Warrior"], 5, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().other(),
                ])),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature or another creature you control dies, each opponent sacrifices a creature of their choice."),
        )
}
