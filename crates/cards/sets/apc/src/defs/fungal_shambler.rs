use crate::ids::FUNGAL_SHAMBLER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fungal Shambler: Trample
// Whenever this creature deals damage to an opponent, you draw a card and that opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FUNGAL_SHAMBLER, "Fungal Shambler", "{4}{B}{G}{U}", &["Fungus", "Beast"], 6, 4)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::Discard {
                    player: PlayerRef::Triggering,
                    count: Some(Amount::Fixed(1)),
                },
            ]),
        )
        .with_text("Whenever this creature deals damage to an opponent, you draw a card and that opponent discards a card."),
    )
}
