use crate::ids::ORACLES_INSIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Oracle's Insight: Enchant creature
// Enchanted creature has "{T}: Scry 1, then draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ORACLES_INSIGHT,
        "Oracle's Insight",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![Effect::scry(1), Effect::draw(1)]),
            )
            .with_text("{T}: Scry 1, then draw a card."),
        ),
    }))
}
