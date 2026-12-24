use crate::ids::MORKRUT_NECROPOD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Morkrut Necropod: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever this creature attacks or blocks, sacrifice another creature or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORKRUT_NECROPOD,
        "Morkrut Necropod",
        "{5}{B}",
        &["Slug", "Horror"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Land])
                    .you_control()
                    .other(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature attacks or blocks, sacrifice another creature or land."),
    )
}
