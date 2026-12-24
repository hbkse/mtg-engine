use crate::ids::FOLD_INTO_AETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Fold into Aether: Counter target spell. If that spell is countered this way, its controller may put a creature card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOLD_INTO_AETHER, "Fold into Aether", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0).named("countered"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("countered"),
                    n: 1,
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::ControllerOfTarget(0),
                    from: CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ]),
    )
}
