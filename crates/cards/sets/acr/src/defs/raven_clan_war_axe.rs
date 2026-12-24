use crate::ids::RAVEN_CLAN_WAR_AXE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Raven Clan War-Axe: When this Equipment enters, you may search your library and/or graveyard for a card named Eivor, Battle-Ready, reveal it, and put it into your hand. If you search your library this way, shuffle.
// Equipped creature gets +2/+0 and has trample.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RAVEN_CLAN_WAR_AXE, "Raven Clan War-Axe", "{1}{R}{W}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Eivor, Battle-Ready"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            })
            .with_text("When this Equipment enters, you may search your library and/or graveyard for a card named Eivor, Battle-Ready, reveal it, and put it into your hand. If you search your library this way, shuffle."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
