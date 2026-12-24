use crate::ids::AIRTIGHT_ALIBI;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Airtight Alibi: Flash
// Enchant creature
// When this Aura enters, untap enchanted creature. It gains hexproof until end of turn. If it's suspected, it's no longer suspected.
// Enchanted creature gets +2/+2 and can't become suspected.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AIRTIGHT_ALIBI,
        "Airtight Alibi",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Sequence(vec![
                Effect::Untap(Objects::Attached),
                Effect::gain_keyword(Objects::Attached, Hexproof),
                // Rule 701.60a: ending a suspicion that isn't there does nothing.
                Effect::Suspect {
                    what: Objects::Attached,
                    suspected: false,
                },
            ]),
        )
        .with_text("When this Aura enters, untap enchanted creature. It gains hexproof until end of turn. If it's suspected, it's no longer suspected."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    // Rules 701.60a / 101.2.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBecomeSuspected,
    }))
}
