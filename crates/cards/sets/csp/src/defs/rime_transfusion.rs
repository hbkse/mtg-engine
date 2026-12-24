use crate::helpers::*;
use crate::ids::RIME_TRANSFUSION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rime Transfusion: Enchant creature
// Enchanted creature gets +2/+1 and has "{S}: This creature can't be blocked this turn except by snow creatures."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RIME_TRANSFUSION,
        "Rime Transfusion",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{S}")],
                vec![],
                Effect::restrict(
                    Objects::This,
                    Restriction::CantBeBlockedBy(
                        ObjectFilter::creature().not_supertype(Supertype::Snow),
                    ),
                ),
            )
            .with_text("{S}: This creature can't be blocked this turn except by snow creatures."),
        ),
    }))
}
