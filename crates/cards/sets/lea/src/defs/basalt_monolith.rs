use crate::helpers::*;
use crate::ids::BASALT_MONOLITH;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Basalt Monolith: This artifact doesn't untap during your untap step.
// {T}: Add {C}{C}{C}.
// {3}: Untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BASALT_MONOLITH, "Basalt Monolith", "{3}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless, Colorless])),
        ))
        .with_ability(
            Ability::activated(vec![mana("{3}")], vec![], Effect::Untap(Objects::This))
                .with_text("{3}: Untap this artifact."),
        )
}
