use crate::helpers::*;
use crate::ids::GELID_SHACKLES;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gelid Shackles: Enchant creature
// Enchanted creature can't block, and its activated abilities can't be activated.
// {S}: Enchanted creature gains defender until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GELID_SHACKLES,
        "Gelid Shackles",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{S}")],
            vec![],
            Effect::gain_keyword(Objects::Attached, Keyword::Defender),
        )
        .with_text("{S}: Enchanted creature gains defender until end of turn."),
    )
}
