use crate::ids::ICY_RECEPTION;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icy Reception: Choose one — • Counter target creature or legendary spell unless its controller pays {3}. • Target creature gets -5/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ICY_RECEPTION, "Icy Reception", "{1}{U}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell().any_of(vec![
                ObjectFilter::spell().with_type(CardType::Creature),
                ObjectFilter::spell().supertype(Supertype::Legendary),
            ]))],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{3}").unwrap(),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, -5, 0)),
    ])
}
