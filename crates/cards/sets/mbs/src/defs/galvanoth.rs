use crate::ids::GALVANOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Galvanoth: At the beginning of your upkeep, you may look at the top card of your library. You may cast it without paying its mana cost if it's an instant or sorcery spell.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(GALVANOTH, "Galvanoth", "{3}{R}{R}", &["Beast"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 701.20e: shown to its controller only.
                    Effect::LookAt {
                        what: top(),
                        player: PlayerRef::Controller,
                    },
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library()
                                .any_type(&[CardType::Instant, CardType::Sorcery]),
                        },
                        Effect::CastIfAble {
less: 0,
                            what: top(),
                            player: PlayerRef::Controller,
                            free: true,
                            optional: true,
                            exiled_instead_of_graveyard: false,
                            cost: None,
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                        },
                    ),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may look at the top card of your library. You may cast it without paying its mana cost if it's an instant or sorcery spell."),
    )
}
