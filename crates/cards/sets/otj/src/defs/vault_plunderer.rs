use crate::ids::VAULT_PLUNDERER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vault Plunderer: When this creature enters, target player draws a card and loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAULT_PLUNDERER,
        "Vault Plunderer",
        "{2}{B}",
        &["Human", "Rogue"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("When this creature enters, target player draws a card and loses 1 life."),
    )
}
