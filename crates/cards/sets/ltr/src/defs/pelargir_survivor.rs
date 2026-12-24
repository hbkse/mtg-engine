use crate::helpers::*;
use crate::ids::PELARGIR_SURVIVOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Pelargir Survivor: {T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.
// {5}{U}, {T}: Target player mills three cards. (They put the top three cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PELARGIR_SURVIVOR,
        "Pelargir Survivor",
        "{1}{U}",
        &["Human", "Peasant"],
        1,
        3,
    )
    .with_ability(instant_or_sorcery_mana(
        vec![Cost::Tap],
        ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("{5}{U}, {T}: Target player mills three cards."),
    )
}
