use crate::ids::TANDEM_LOOKOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::{DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tandem Lookout: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Tandem Lookout is paired with another creature, each of those creatures has "Whenever this creature deals damage to an opponent, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANDEM_LOOKOUT,
        "Tandem Lookout",
        "{2}{U}",
        &["Human", "Scout"],
        2,
        1,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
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
    ))
}
