use crate::ids::SERPENTS_SOUL_JAR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Serpent's Soul-Jar: Whenever an Elf you control dies, exile it.
// {T}, Pay 2 life: Until end of turn, you may cast a creature spell from among cards exiled with this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SERPENTS_SOUL_JAR, "Serpent's Soul-Jar", "{2}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().subtype("Elf").you_control()),
                vec![],
                // Rule 607.2a: exiled with this artifact.
                Effect::ExileWithSource(Objects::Triggering),
            )
            .with_text("Whenever an Elf you control dies, exile it."),
        )
        .with_ability(
            // Rules 601.3 / 607.2a: any one of them, chosen as it's cast.
            Ability::activated(
                vec![Cost::Tap, Cost::PayLife(2)],
                vec![],
                Effect::MayPlay {
                    what: Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source()),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        up_to: Some(1),
                        spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                        ..PlayTerms::default()
                    },
                },
            )
            .with_text("{T}, Pay 2 life: Until end of turn, you may cast a creature spell from among cards exiled with this artifact."),
        )
}
