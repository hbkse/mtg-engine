use crate::helpers::*;
use crate::ids::LUNARCH_MANTLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lunarch Mantle: Enchant creature
// Enchanted creature gets +2/+2 and has "{1}, Sacrifice a permanent: This creature gains flying until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LUNARCH_MANTLE,
        "Lunarch Mantle",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent()),
                ],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{1}, Sacrifice a permanent: This creature gains flying until end of turn."),
        ),
    }))
}
