use crate::helpers::*;
use crate::ids::VENGEFUL_REGROWTH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeful Regrowth: Return up to three target land cards from your graveyard to the battlefield tapped. Create that many 4/2 green Plant Warrior creature tokens with reach.
// Flashback {6}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VENGEFUL_REGROWTH, "Vengeful Regrowth", "{4}{G}{G}")
        .spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                )
                .up_to(Amount::Fixed(3)),
            ],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::EachTarget,
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("returned"),
                // Ruling: as many as were returned, not as were targeted.
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("otc", token_ids::PLANT_WARRIOR)),
                    count: Amount::named("returned"),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
        .with_ability(Ability::flashback("{6}{G}{G}"))
}
