use crate::helpers::*;
use crate::ids::PRISMATIC_STRANDS;
use mtg_engine_core::ability::{Ability, Cost, KeywordCost, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prismatic Strands: Prevent all damage that sources of the color of your choice would deal this turn.
// Flashback—Tap an untapped white creature you control. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRISMATIC_STRANDS, "Prismatic Strands", "{2}{W}")
        // Rules 105.4 / 611.2a: from any source of that color, later ones too.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::this_turn_only(StaticAbility::Prevent {
                    combat: None,
                    to: None,
                    to_player: None,
                    from: Some(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                    amount: PreventionAmount::All,
                    then: None,
                }),
            ]),
        )
        .with_ability(Ability::Flashback(KeywordCost::Mana(ManaCost::default())))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::tap_matching(
            creatures_you_control().color(Color::White),
            1,
        )))
}
