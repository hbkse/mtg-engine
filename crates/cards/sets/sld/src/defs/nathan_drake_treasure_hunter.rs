use crate::helpers::*;
use crate::ids::NATHAN_DRAKE_TREASURE_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nathan Drake, Treasure Hunter: First strike
// You may spend mana as though it were mana of any color to cast spells you don't own or to activate abilities of permanents you control but don't own.
// Whenever Nathan Drake attacks, exile the top card of each player's library. You may cast a spell from among those cards.
pub fn card() -> CardDefinition {
    let not_yours = || !Predicate::Owner(ControllerFilter::You);
    CardDefinition::creature(NATHAN_DRAKE_TREASURE_HUNTER, "Nathan Drake, Treasure Hunter", "{U}{B}{R}", &["Human", "Rogue"], 3, 2)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        // Rule 609.4b.
        .with_ability(Ability::Static(StaticAbility::AnyColorForSpells {
            spells: ObjectFilter::in_zone(FilterZone::Any).with(not_yours()),
        }))
        .with_ability(Ability::Static(StaticAbility::SpendAsThoughAnyColor {
            mana: None,
            abilities_of: ObjectFilter::permanent().you_control().with(not_yours()),
            any_type: false,
        }))
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                // Rule 608.2g: cast as this resolves, paying its costs.
                Effect::cast_any_number(
                    Objects::Matching(
                        ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                    ),
                    false,
                )
                .cast_up_to(1),
            ]))
            .with_text("Whenever Nathan Drake attacks, exile the top card of each player's library. You may cast a spell from among those cards."),
        )
}
