use crate::helpers::*;
use crate::ids::GIDEONS_RESOLVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gideon's Resolve: When this enchantment enters, you may search your library and/or graveyard for a card named Gideon, Martial Paragon, reveal it, and put it into your hand. If you search your library this way, shuffle.
// Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GIDEONS_RESOLVE, "Gideon's Resolve", "{4}{W}")
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).named("Gideon, Martial Paragon"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            })
            .with_text("When this enchantment enters, you may search your library and/or graveyard for a card named Gideon, Martial Paragon, reveal it, and put it into your hand. If you search your library this way, shuffle."),
        )
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
}
