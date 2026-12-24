use crate::helpers::*;
use crate::ids::GRIM_MONOLITH;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Grim Monolith: This artifact doesn't untap during your untap step.
// {T}: Add {C}{C}{C}.
// {4}: Untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRIM_MONOLITH, "Grim Monolith", "{2}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        ))
        .with_ability(
            Ability::activated(vec![mana("{4}")], vec![], Effect::Untap(Objects::This))
                .with_text("{4}: Untap this artifact."),
        )
}
