use crate::helpers::*;
use crate::ids::CARIBOU_RANGE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Caribou Range: Enchant land you control
// Enchanted land has "{W}{W}, {T}: Create a 0/1 white Caribou creature token."
// Sacrifice a Caribou token: You gain 1 life.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints this Caribou: defined here.
    let caribou = CardDefinition::creature_token("Caribou", &[Color::White], &["Caribou"], 0, 1);
    CardDefinition::aura(
        CARIBOU_RANGE,
        "Caribou Range",
        "{2}{W}{W}",
        ObjectFilter::permanent().with_type(Land).you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{W}{W}"), Cost::Tap],
                vec![],
                Effect::create_tokens(caribou, 1),
            )
            .with_text("{W}{W}, {T}: Create a 0/1 white Caribou creature token."),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .subtype("Caribou")
                    .token(true)
                    .you_control(),
            )],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Sacrifice a Caribou token: You gain 1 life."),
    )
}
