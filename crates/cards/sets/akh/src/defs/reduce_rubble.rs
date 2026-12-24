use crate::helpers::*;
use crate::ids::REDUCE_RUBBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Reduce // Rubble
// Reduce ({2}{U}, Instant): Counter target spell unless its controller pays {3}.
// Rubble ({2}{R}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Up to three target lands don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    let id = REDUCE_RUBBLE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Reduce", "{2}{U}").spell(
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
        CardDefinition::sorcery(id, "Rubble", "{2}{R}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                        .up_to(Amount::Fixed(3)),
                ],
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ),
    )
}
