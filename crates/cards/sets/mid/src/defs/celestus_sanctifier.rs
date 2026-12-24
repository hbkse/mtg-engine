use crate::ids::CELESTUS_SANCTIFIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Celestus Sanctifier: If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, look at the top two cards of your library. Put one of them into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CELESTUS_SANCTIFIER, "Celestus Sanctifier", "{2}{W}", &["Human", "Cleric"], 3, 2)
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
        .with_ability(Ability::triggered(
        Trigger::day_night_changes(),
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(2),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
    .with_text("Whenever day becomes night or night becomes day, look at the top two cards of your library. Put one of them into your graveyard."))
}
