use crate::ids::REGNAS_SANCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Regna's Sanction: For each player, choose friend or foe. Each friend puts a +1/+1 counter on each creature they control. Each foe chooses one untapped creature they control, then taps the rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REGNAS_SANCTION, "Regna's Sanction", "{3}{W}").spell(
        vec![],
        Effect::friend_or_foe(
            Effect::ForEachPlayer {
                players: PlayerRef::EachFriend,
                effect: Box::new(Effect::performed_by(
                    PlayerRef::ThatPlayer,
                    Effect::PutCounters {
                        on: Objects::Matching(ObjectFilter::creature().controlled_by_that_player()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                )),
            },
            // Rule 101.4: the foes choose in turn order, then all the rest
            // are tapped at the same time.
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachFoe,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature()
                            .tapped(false)
                            .controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("kept"),
                // The rest: a foe with no untapped creature kept none, and
                // has none to tap.
                Effect::Tap(Objects::Matching(
                    ObjectFilter::creature()
                        .tapped(false)
                        .other_than(Objects::named("kept"))
                        .with(Predicate::ControllerControls(Box::new(
                            ObjectFilter::permanent().among(Objects::named("kept")),
                        ))),
                )),
            ]),
        ),
    )
}
