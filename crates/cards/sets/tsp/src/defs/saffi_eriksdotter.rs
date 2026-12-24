use crate::ids::SAFFI_ERIKSDOTTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saffi Eriksdotter: Sacrifice Saffi Eriksdotter: When target creature is put into your graveyard this turn, return that card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAFFI_ERIKSDOTTER,
        "Saffi Eriksdotter",
        "{G}{W}",
        &["Human", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            // Rule 603.7b: a delayed trigger this turn; its Target(0) is the
            // card the creature became. An opponent's creature goes to its
            // owner's graveyard, which isn't yours: it isn't returned.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::card_in_graveyard().you_own(),
                    },
                    Effect::put_onto_battlefield(Objects::Target(0)),
                ),
            )
            .this_turn(),
        )
        .with_text("Sacrifice Saffi Eriksdotter: When target creature is put into your graveyard this turn, return that card to the battlefield."),
    )
}
