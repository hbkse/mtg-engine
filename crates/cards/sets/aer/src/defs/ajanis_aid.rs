use crate::ids::AJANIS_AID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, DamageShield, DamageTo, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ajani's Aid: When this enchantment enters, you may search your library and/or graveyard for a card named Ajani, Valiant Protector, reveal it, and put it into your hand. If you search your library this way, shuffle.
// Sacrifice this enchantment: Prevent all combat damage a creature of your choice would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AJANIS_AID, "Ajani's Aid", "{2}{G}{W}")
        .with_ability(
            Ability::when_enters(Effect::Optional {
                // Rules 608.2d, 701.23a: the library, the graveyard or both;
                // only a library searched is shuffled.
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Ajani, Valiant Protector"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            })
            .with_text("When this enchantment enters, you may search your library and/or graveyard for a card named Ajani, Valiant Protector, reveal it, and put it into your hand. If you search your library this way, shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                DamageShield::to(DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::EachPlayer),
                    DamageTo::Each(ObjectFilter::permanent()),
                ]))
                .combat()
                .from_chosen_source(ObjectFilter::creature()),
            )
            .with_text("Sacrifice this enchantment: Prevent all combat damage a creature of your choice would deal this turn."),
        )
}
