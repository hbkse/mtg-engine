use crate::ids::THIEVING_OTTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thieving Otter: Whenever this creature deals damage to an opponent, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THIEVING_OTTER, "Thieving Otter", "{2}{U}", &["Otter"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals damage to an opponent, draw a card."),
        )
}
