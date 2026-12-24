use crate::helpers::*;
use crate::ids::WILL_OF_THE_ABZAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Will of the Abzan: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Any number of target opponents each sacrifice a creature with the greatest power among creatures that player controls and lose 3 life.
// • Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILL_OF_THE_ABZAN, "Will of the Abzan", "{3}{B}")
        .modal(vec![
            (
                vec![TargetSpec::opponent().any_number()],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachTargetPlayer,
                        filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                        count: Amount::Fixed(1),
                    },
                    lose(3, PlayerRef::EachTargetPlayer),
                ]),
            ),
            (
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
        ])
        // Rules 700.2d / 601.2b, judged as the modes are chosen.
        .choosing_more_if(you_control_a_commander(), 1, 2)
}
