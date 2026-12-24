use crate::helpers::*;
use crate::ids::FARMSTEAD_GLEANER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Farmstead Gleaner: This creature doesn't untap during your untap step.
// {2}, {Q}: Put a +1/+1 counter on this creature. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FARMSTEAD_GLEANER,
        "Farmstead Gleaner",
        "{3}",
        &["Scarecrow"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Untap],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{2}, {Q}: Put a +1/+1 counter on this creature."),
    )
}
