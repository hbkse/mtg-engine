use crate::helpers::*;
use crate::ids::SINGING_BELL_STRIKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Singing Bell Strike: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// Enchanted creature has "{6}: Untap this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SINGING_BELL_STRIKE,
        "Singing Bell Strike",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![mana("{6}")], vec![], Effect::Untap(Objects::This))
                .with_text("{6}: Untap this creature."),
        ),
    }))
}
