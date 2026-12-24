use crate::ids::LORE_POSITRONIC_PROVOCATEUR;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lore, Positronic Provocateur: When Lore enters, choose one —
// • Target creature gets +1/+0 until end of turn and can't be blocked this turn.
// • Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORE_POSITRONIC_PROVOCATEUR,
        "Lore, Positronic Provocateur",
        "{1}{U/B}{U/B}",
        &["Android", "Rogue"],
        2,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(ObjectFilter::creature())],
                    Effect::seq(vec![
                        Effect::pump(0, 1, 0),
                        Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    ]),
                ),
                (vec![], Effect::surveil(2)),
            ],
            false,
        )
        .with_text("When Lore enters, choose one —\n• Target creature gets +1/+0 until end of turn and can't be blocked this turn.\n• Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)"),
    )
}
