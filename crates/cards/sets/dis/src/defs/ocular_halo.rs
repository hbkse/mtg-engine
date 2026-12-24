use crate::helpers::*;
use crate::ids::OCULAR_HALO;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ocular Halo: Enchant creature
// Enchanted creature has "{T}: Draw a card."
// {W}: Enchanted creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        OCULAR_HALO,
        "Ocular Halo",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1))
                .with_text("{T}: Draw a card."),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::Attached, Keyword::Vigilance),
        )
        .with_text("{W}: Enchanted creature gains vigilance until end of turn."),
    )
}
