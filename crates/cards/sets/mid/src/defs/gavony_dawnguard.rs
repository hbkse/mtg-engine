use crate::ids::GAVONY_DAWNGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gavony Dawnguard: Ward {1}
// If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, look at the top four cards of your library. You may reveal a creature card with mana value 3 or less from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GAVONY_DAWNGUARD, "Gavony Dawnguard", "{1}{W}{W}", &["Human", "Soldier"], 3, 3)
        .with_ability(Ability::ward("{1}", 0))
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
        .with_ability(Ability::triggered(
        Trigger::day_night_changes(),
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .max_mana_value(3),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        },
    )
    .with_text("Whenever day becomes night or night becomes day, look at the top four cards of your library. You may reveal a creature card with mana value 3 or less from among them and put it into your hand. Put the rest on the bottom of your library in any order."))
}
