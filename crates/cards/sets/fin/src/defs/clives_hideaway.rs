use crate::helpers::*;
use crate::ids::CLIVES_HIDEAWAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Clive's Hideaway: Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// {T}: Add {C}.
// {2}, {T}: You may play the exiled card without paying its mana cost if you control four or more legendary creatures.
pub fn card() -> CardDefinition {
    let exiled = || Objects::ExiledWithThis;
    CardDefinition::land(CLIVES_HIDEAWAY, "Clive's Hideaway")
        .with_subtypes(&["Town"])
        .with_ability(Ability::hideaway(4))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::when(
                    control_at_least(
                        ObjectFilter::creature().supertype(Supertype::Legendary),
                        4,
                    ),
                    // Rules 406.3a / 305.9: turned face up as it's played, a
                    // land is played as the land play (if able), anything
                    // else cast.
                    Effect::if_else(
                        Condition::Matches {
                            what: exiled(),
                            filter: ObjectFilter::in_zone(FilterZone::Exile)
                                .with(Predicate::TypeFaceUp(vec![CardType::Land])),
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::PlayLand(exiled())),
                        },
                        Effect::CastIfAble {
less: 0,
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                            what: exiled(),
                            player: PlayerRef::Controller,
                            free: true,
                            optional: true,
                            exiled_instead_of_graveyard: false,
                            cost: None,
                        },
                    ),
                ),
            )
            .with_text("{2}, {T}: You may play the exiled card without paying its mana cost if you control four or more legendary creatures."),
        )
}
