use crate::helpers::*;
use crate::ids::KUMANO_MASTER_YAMABUSHI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Kumano, Master Yamabushi: {1}{R}: Kumano deals 1 damage to any target.
// If a creature dealt damage by Kumano this turn would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUMANO_MASTER_YAMABUSHI,
        "Kumano, Master Yamabushi",
        "{3}{R}{R}",
        &["Human", "Shaman"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}{R}: Kumano deals 1 damage to any target."),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().damaged_by_source(),
        },
        instead: Instead::Exile,
    }))
}
