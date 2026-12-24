use crate::ids::STICK_TOGETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Stick Together: Each player chooses a party from among creatures they control, then sacrifices the rest. (To choose a party, choose up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::creature().controlled_by_that_player();
    let party = || {
        ["Cleric", "Rogue", "Warrior", "Wizard"]
            .map(|t| theirs().subtype(t))
            .to_vec()
    };
    CardDefinition::sorcery(STICK_TOGETHER, "Stick Together", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 700.8d / 101.4: up to one creature of each type; each player
            // chooses in turn, then all are sacrificed at once.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: theirs().any_of(party()),
                    count: Amount::Fixed(4),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![Together::EachMatchesADifferent(party())],
                }),
            }
            .named("parties"),
            Effect::its_controller_sacrifices(Objects::Matching(
                ObjectFilter::creature().other_than(Objects::named("parties")),
            )),
        ]),
    )
}
