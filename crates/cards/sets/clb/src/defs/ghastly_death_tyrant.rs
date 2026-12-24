use crate::helpers::*;
use crate::ids::GHASTLY_DEATH_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghastly Death Tyrant: When this creature enters, choose one —
// • Disintegration Ray — Destroy target enchantment an opponent controls. You lose life equal to its mana value.
// • Death Ray — Creatures you control gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
    GHASTLY_DEATH_TYRANT,
    "Ghastly Death Tyrant",
    "{4}{B}{B}",
    &["Beholder", "Skeleton"],
    6,
    5,
)
.with_ability(
    Ability::triggered_modal(
        Trigger::this_enters(),
        None,
        vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    // Rule 608.2h: as it last existed, if it was destroyed.
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        },
                    },
                ]),
            ),
            (
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Deathtouch,
                ),
            ),
        ],
        false,
    )
    .with_text("When this creature enters, choose one —\n• Disintegration Ray — Destroy target enchantment an opponent controls. You lose life equal to its mana value.\n• Death Ray — Creatures you control gain deathtouch until end of turn."),
)
}
