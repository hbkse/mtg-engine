use crate::helpers::*;
use crate::ids::CAT_BURGLAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Cat Burglar: {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAT_BURGLAR,
        "Cat Burglar",
        "{3}{B}",
        &["Kor", "Rogue", "Minion"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("{2}{B}, {T}: Target player discards a card. Activate only as a sorcery."),
    )
}
