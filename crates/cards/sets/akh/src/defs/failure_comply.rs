use crate::ids::FAILURE_COMPLY;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// Failure // Comply
// Failure ({1}{U}, Instant): Return target spell to its owner's hand.
// Comply ({W}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Choose a card name. Until your next turn, your opponents can't cast spells with the chosen name.
pub fn card() -> CardDefinition {
    let id = FAILURE_COMPLY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Failure", "{1}{U}").spell(
            vec![TargetSpec::spell()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Comply", "{W}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                // Rules 608.2h / 611.2c: the name is fixed as the effect begins.
                Effect::seq(vec![
                    Effect::ChooseCardName(EnterChoiceKind::CardName),
                    Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                        PlayerRef::EachOpponent,
                        StaticAbility::CantCast {
                            spells: ObjectFilter::spell().chosen_name(),
                            casters: Who::You,
                        },
                    ))),
                ]),
            ),
    )
}
