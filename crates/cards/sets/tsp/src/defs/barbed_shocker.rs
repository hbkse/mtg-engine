use crate::ids::BARBED_SHOCKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Barbed Shocker: Trample, haste
// Whenever this creature deals damage to a player, that player discards all the cards in their hand, then draws that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARBED_SHOCKER, "Barbed Shocker", "{3}{R}", &["Insect"], 2, 2)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Triggering,
                        count: None,
                    }.named("discarded"),
                    Effect::DrawCards {
                        player: PlayerRef::Triggering,
                        count: Amount::named("discarded"),
                    },
                ]),
            )
            .with_text("Whenever this creature deals damage to a player, that player discards all the cards in their hand, then draws that many cards."),
        )
}
