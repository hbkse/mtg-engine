use crate::ids::SPELL_QUELLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spell Queller: Flash
// Flying
// When this creature enters, exile target spell with mana value 4 or less.
// When this creature leaves the battlefield, the exiled card's owner may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPELL_QUELLER, "Spell Queller", "{1}{W}{U}", &["Spirit"], 2, 3)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(4))],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("When this creature enters, exile target spell with mana value 4 or less."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::CastIfAble {
less: 0,
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .exiled_with_source()
                                .owned_by(ControllerFilter::ThatPlayer),
                        ),
                        player: PlayerRef::ThatPlayer,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    }),
                },
            )
            .with_text("When this creature leaves the battlefield, the exiled card's owner may cast that card without paying its mana cost."),
        )
}
