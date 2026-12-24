use crate::helpers::*;
use crate::ids::THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Thousand Moons Smithy: When Thousand Moons Smithy enters, create a white Gnome Soldier artifact creature token with "This token's power and toughness are each equal to the number of artifacts and/or creatures you control."
// At the beginning of your first main phase, you may tap five untapped artifacts and/or creatures you control. If you do, transform Thousand Moons Smithy.
// // Barracks of the Thousand: (Transforms from Thousand Moons Smithy.)
// {T}: Add {W}.
// Whenever you cast an artifact or creature spell using mana produced by Barracks of the Thousand, create a white Gnome Soldier artifact creature token with "This token's power and toughness are each equal to the number of artifacts and/or creatures you control."
pub fn card() -> CardDefinition {
    let gnome_soldier = || Effect::create_tokens(token("lci", token_ids::GNOME_SOLDIER), 1);
    CardDefinition::artifact(
        THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND,
        "Thousand Moons Smithy",
        "{2}{W}{W}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(gnome_soldier())
            .with_text("When Thousand Moons Smithy enters, create a white Gnome Soldier artifact creature token with \"This token's power and toughness are each equal to the number of artifacts and/or creatures you control.\""),
    )
    // Rule 505.1a: the first main phase is the precombat main phase.
    // Rule 118.12: tapping them is a cost paid as it resolves.
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::if_you_tap(artifact_or_creature(), 5, Effect::Transform(Objects::This)),
        )
        .with_text("At the beginning of your first main phase, you may tap five untapped artifacts and/or creatures you control. If you do, transform Thousand Moons Smithy."),
    )
    .with_back_face(
        CardDefinition::land(
            THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND,
            "Barracks of the Thousand",
        )
        .also_type(CardType::Artifact)
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::White))
        // Mana from this permanent spent to cast it (rules 601.2h, 106.3).
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(
                    ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Creature]),
                ),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaFromSourcesSpentToCast(ObjectFilter::attached_self()),
                    },
                    n: 1,
                },
                vec![],
                gnome_soldier(),
            )
            .with_text("Whenever you cast an artifact or creature spell using mana produced by Barracks of the Thousand, create a white Gnome Soldier artifact creature token with \"This token's power and toughness are each equal to the number of artifacts and/or creatures you control.\""),
        ),
    )
}
