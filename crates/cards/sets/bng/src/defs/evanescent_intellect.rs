use crate::helpers::*;
use crate::ids::EVANESCENT_INTELLECT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Evanescent Intellect: Enchant creature
// Enchanted creature has "{1}{U}, {T}: Target player mills three cards."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EVANESCENT_INTELLECT,
        "Evanescent Intellect",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("{1}{U}, {T}: Target player mills three cards."),
        ),
    }))
}
