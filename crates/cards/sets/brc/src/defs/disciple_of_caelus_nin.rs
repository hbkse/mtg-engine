use crate::helpers::*;
use crate::ids::DISCIPLE_OF_CAELUS_NIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Disciple of Caelus Nin: When this creature enters, starting with you, each player chooses up to five permanents they control. All permanents other than this creature that weren't chosen this way phase out.
// Permanents can't phase in.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISCIPLE_OF_CAELUS_NIN, "Disciple of Caelus Nin", "{4}{W}", &["Human", "Wizard"], 3, 4)
.with_ability(Ability::when_enters(Effect::seq(vec![
    Effect::ForEachPlayer {
        players: PlayerRef::EachPlayerStartingWithYou,
        effect: Box::new(Effect::ChooseObjects {
            chooser: PlayerRef::ThatPlayer,
            filter: ObjectFilter::permanent().controlled_by_that_player(),
            count: Amount::Fixed(5),
            add_to_chosen: true,
            per_type: false,
            up_to: true,
            together: vec![],
        }),
    }.named("chosen"),
    Effect::phase_out(Objects::Matching(ObjectFilter::permanent().other().other_than(Objects::named("chosen")))),
]))
.with_text("When this creature enters, starting with you, each player chooses up to five permanents they control. All permanents other than this creature that weren't chosen this way phase out."))
.with_ability(Ability::Static(StaticAbility::PermanentsCantPhaseIn))
}
