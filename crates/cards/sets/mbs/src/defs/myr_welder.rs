use crate::ids::MYR_WELDER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Myr Welder: Imprint — {T}: Exile target artifact card from a graveyard.
// This creature has all activated abilities of all cards exiled with it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_WELDER, "Myr Welder", "{3}", &["Myr"], 1, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
                )],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("Imprint — {T}: Exile target artifact card from a graveyard."),
        )
        // Rule 613.1f: an ability-adding effect.
        .with_ability(Ability::Static(StaticAbility::has_abilities_of(
            ObjectFilter::card_in_exile().exiled_with_source(),
            false,
        )))
}
