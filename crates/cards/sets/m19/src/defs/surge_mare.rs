use crate::helpers::*;
use crate::ids::SURGE_MARE;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Surge Mare: This creature can't be blocked by green creatures.
// Whenever this creature deals damage to an opponent, you may draw a card. If you do, discard a card.
// {1}{U}: This creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SURGE_MARE, "Surge Mare", "{U}{U}", &["Horse", "Fish"], 0, 5)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Green)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever this creature deals damage to an opponent, you may draw a card. If you do, discard a card."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}{U}")], vec![], Effect::pump_self(2, -2))
                .with_text("{1}{U}: This creature gets +2/-2 until end of turn."),
        )
}
