use crate::helpers::*;
use crate::ids::IDOL_OF_ENDURANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Idol of Endurance: When this artifact enters, exile all creature cards with mana value 3 or less from your graveyard until this artifact leaves the battlefield.
// {1}{W}, {T}: Until end of turn, you may cast a creature spell from among cards exiled with this artifact without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IDOL_OF_ENDURANCE, "Idol of Endurance", "{2}{W}")
        .with_ability(
            // Rule 610.3: they return as the artifact leaves.
            Ability::when_enters(Effect::Exile {
                what: Objects::Matching(creature_card_in_your_graveyard().max_mana_value(3)),
                until_source_leaves: true,
            })
            .with_text("When this artifact enters, exile all creature cards with mana value 3 or less from your graveyard until this artifact leaves the battlefield."),
        )
        .with_ability(
            // Rules 601.3 / 607.2a: any one of them, chosen as it's cast.
            Ability::activated(
                vec![mana("{1}{W}"), Cost::Tap],
                vec![],
                Effect::MayPlay {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .with(Predicate::Type(vec![CardType::Creature]))
                            .exiled_with_source(),
                    ),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: true,
                    terms: PlayTerms {
                        up_to: Some(1),
                        ..PlayTerms::default()
                    },
                },
            )
            .with_text("{1}{W}, {T}: Until end of turn, you may cast a creature spell from among cards exiled with this artifact without paying its mana cost."),
        )
}
