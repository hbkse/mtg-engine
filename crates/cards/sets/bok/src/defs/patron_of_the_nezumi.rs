use crate::helpers::*;
use crate::ids::PATRON_OF_THE_NEZUMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Patron of the Nezumi: Rat offering (You may cast this spell any time you could cast an instant by sacrificing a Rat and paying the difference in mana costs between this and the sacrificed Rat. Mana cost includes color.)
// Whenever a permanent is put into an opponent's graveyard, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_NEZUMI,
        "Patron of the Nezumi",
        "{5}{B}{B}",
        &["Spirit"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::offering(ObjectFilter::permanent().subtype("Rat")))
    .with_ability(
        Ability::triggered(
            // Rule 110.4: a permanent goes there from the battlefield.
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().owned_by(ControllerFilter::Opponent),
                FilterZone::Battlefield,
            ),
            vec![],
            lose(1, PlayerRef::OwnerOf(That::Triggering)),
        )
        .with_text(
            "Whenever a permanent is put into an opponent's graveyard, that player loses 1 life.",
        ),
    )
}
