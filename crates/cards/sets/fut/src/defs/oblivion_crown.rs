use crate::ids::OBLIVION_CROWN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Oblivion Crown: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature has "Discard a card: This creature gets +1/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        OBLIVION_CROWN,
        "Oblivion Crown",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(1, 1))
                .with_text("Discard a card: This creature gets +1/+1 until end of turn."),
        ),
    }))
}
