use crate::ids::NAHIRIS_LITHOFORMING;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nahiri's Lithoforming: Sacrifice X lands. For each land sacrificed this way, draw a card. You may play X additional lands this turn. Lands you control enter tapped this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NAHIRIS_LITHOFORMING, "Nahiri's Lithoforming", "{X}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::X,
            }
            .named("sacrificed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("sacrificed"),
            },
            // Rule 305.2a: each is another land play.
            Effect::Repeat {
                times: Amount::X,
                effect: Box::new(Effect::this_turn_only(StaticAbility::AdditionalLand)),
            },
            // Rules 614.1c / 611.2a.
            Effect::this_turn_only(StaticAbility::EntersTapped {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            }),
        ]),
    )
}
