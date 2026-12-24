use crate::helpers::*;
use crate::ids::INCRIMINATING_IMPETUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Incriminating Impetus: Enchant creature
// When this Aura enters, suspect enchanted creature. (It has menace and can't block.)
// Enchanted creature gets +2/+2 and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INCRIMINATING_IMPETUS,
        "Incriminating Impetus",
        "{2}{B/R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::suspect(Objects::Attached)).with_text(
            "When this Aura enters, suspect enchanted creature. (It has menace and can't block.)",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    // Rule 701.15b: goaded, by this Aura's controller, while attached.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::Goaded,
    }))
}
