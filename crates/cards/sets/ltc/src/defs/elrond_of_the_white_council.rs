use crate::helpers::*;
use crate::ids::ELROND_OF_THE_WHITE_COUNCIL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Elrond of the White Council: Secret council — When Elrond enters, each player secretly votes for fellowship or aid, then those votes are revealed. For each fellowship vote, the voter chooses a creature they control. You gain control of each creature chosen this way, and they gain "This creature can't attack its owner." Then for each aid vote, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELROND_OF_THE_WHITE_COUNCIL, "Elrond of the White Council", "{3}{G}{U}", &["Elf", "Noble"], 3, 3).legendary()
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![
    Effect::vote(&["fellowship", "aid"]).secretly(),
    Effect::for_each_vote(0, Effect::ChooseObjects {
        chooser: PlayerRef::ThatPlayer,
        filter: ObjectFilter::creature().controlled_by_that_player(),
        count: Amount::Fixed(1), add_to_chosen: true, per_type: false, up_to: false, together: vec![],
    }).named("chosen"),
    Effect::GainControl { what: Objects::named("chosen"), player: PlayerRef::Controller, until_end_of_turn: false },
    Effect::Continuous {
        what: Objects::named("chosen"),
        // Rule 508.1c: the player only; "you" here is the player attacked.
        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackPlayerUnless(Condition::Not(Box::new(Condition::Matches { what: Objects::This, filter: ObjectFilter::in_zone(FilterZone::Any).you_own() }))),
        }))),
        until_end_of_turn: false,
    },
    Effect::for_each_vote(1, plus_counter(Objects::Matching(creatures_you_control()))),
])).with_text("Secret council — When Elrond enters, each player secretly votes for fellowship or aid, then those votes are revealed. For each fellowship vote, the voter chooses a creature they control. You gain control of each creature chosen this way, and they gain \"This creature can't attack its owner.\" Then for each aid vote, put a +1/+1 counter on each creature you control."))
}
