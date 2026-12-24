use crate::helpers::*;
use crate::ids::GHOULISH_IMPETUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ghoulish Impetus: Enchant creature
// Enchanted creature gets +1/+1, has deathtouch, and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// When enchanted creature dies, return this card to the battlefield at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GHOULISH_IMPETUS, "Ghoulish Impetus", "{2}{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Deathtouch))
        // Rule 701.15b: goaded for as long as this enchants it.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::Goaded,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                // Rule 303.4f: as it enters, its controller chooses what it
                // enchants.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            )
            .with_text("When enchanted creature dies, return this card to the battlefield at the beginning of the next end step."),
        )
}
