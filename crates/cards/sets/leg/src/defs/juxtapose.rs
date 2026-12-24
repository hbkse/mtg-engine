use crate::ids::JUXTAPOSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Juxtapose: You and target player exchange control of the creature you each control with the greatest mana value. Then exchange control of artifacts the same way. If two or more permanents a player controls are tied for greatest, their controller chooses one of them.
pub fn card() -> CardDefinition {
    // Rules 202.3 / 701.12b: each player's permanent of the type with the
    // greatest mana value, chosen by its controller among ties (the engine
    // doesn't ask when there's one), then exchanged.
    let exchange = |kind: CardType| {
        let greatest = |who: ControllerFilter| {
            ObjectFilter::permanent()
                .with_type(kind)
                .controlled_by(who)
                .greatest_mana_value_among_its_controllers(
                    ObjectFilter::permanent().with_type(kind),
                )
        };
        let choose = |chooser: PlayerRef, who: ControllerFilter| Effect::ChooseObjects {
            chooser,
            filter: greatest(who),
            count: Amount::Fixed(1),
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        };
        Effect::seq(vec![
            choose(PlayerRef::Controller, ControllerFilter::You).named("yours"),
            choose(PlayerRef::Target(0), ControllerFilter::TargetPlayer(0)).named("theirs"),
            Effect::ExchangeControl {
                a: Objects::named("yours"),
                b: Objects::named("theirs"),
            },
        ])
    };
    CardDefinition::sorcery(JUXTAPOSE, "Juxtapose", "{3}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            exchange(CardType::Creature),
            exchange(CardType::Artifact),
        ]),
    )
}
