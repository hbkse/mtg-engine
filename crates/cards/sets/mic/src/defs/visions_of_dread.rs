use crate::ids::VISIONS_OF_DREAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Visions of Dread: Target opponent puts a creature card of their choice from their graveyard onto the battlefield under your control.
// Flashback {8}{B}{B}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISIONS_OF_DREAD, "Visions of Dread", "{2}{B}")
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .owned_by(ControllerFilter::TargetPlayer(0)),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::put_onto_battlefield(Objects::named("chosen")),
            ]),
        )
        // Rules 601.2f / 118.7a.
        .with_ability(Ability::flashback("{8}{B}{B}"))
        .with_ability(Ability::CostsLessBy(Amount::IfElse {
            condition: Box::new(Condition::AlternativeCostPaid(AlternativeCost::Flashback)),
            then: Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::commander_in_play_or_command_zone(
                    ControllerFilter::You,
                )),
                what: Aggregate::GreatestManaValue,
            }),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
}
