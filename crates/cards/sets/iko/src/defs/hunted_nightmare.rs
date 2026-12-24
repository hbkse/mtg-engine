use crate::helpers::*;
use crate::ids::HUNTED_NIGHTMARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hunted Nightmare: Menace
// When this creature enters, target opponent puts a deathtouch counter on a creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTED_NIGHTMARE, "Hunted Nightmare", "{1}{B}{B}", &["Nightmare"], 4, 5)
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::opponent()],
        Effect::ForEachPlayer {
            players: PlayerRef::Target(0),
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::ThatPlayer,
                    ObjectFilter::creature().controlled_by_that_player(),
                    1,
                ).named("chosen"),
                put_counters(Objects::named("chosen"), named("deathtouch"), 1),
            ])),
        },
    )
    .with_text("When this creature enters, target opponent puts a deathtouch counter on a creature they control."))
}
