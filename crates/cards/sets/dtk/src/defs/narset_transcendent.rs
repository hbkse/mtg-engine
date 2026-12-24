use crate::helpers::*;
use crate::ids::NARSET_TRANSCENDENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Narset Transcendent: +1: Look at the top card of your library. If it's a noncreature, nonland card, you may reveal it and put it into your hand.
// −2: When you next cast an instant or sorcery spell from your hand this turn, it gains rebound. (Exile the spell as it resolves. At the beginning of your next upkeep, you may cast that card from exile without paying its mana cost.)
// −9: You get an emblem with "Your opponents can't cast noncreature spells."
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::planeswalker(NARSET_TRANSCENDENT, "Narset Transcendent", "{2}{W}{U}", "Narset", 6)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::LookAt { what: top(), player: PlayerRef::Controller },
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().not_type(CardType::Creature).not_type(CardType::Land),
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::seq(vec![
                                Effect::Reveal(top()),
                                Effect::ReturnToHand(top()),
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("+1: Look at the top card of your library. If it's a noncreature, nonland card, you may reveal it and put it into your hand."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell().cast_from_hand()),
                    effect: Box::new(Effect::gain_keyword(Objects::Triggering, Keyword::Rebound)),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("−2: When you next cast an instant or sorcery spell from your hand this turn, it gains rebound."),
        )
        .with_ability(
            Ability::loyalty(
                -9,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::CantCast {
                        spells: noncreature_spell(),
                        casters: Who::Opponent,
                    })],
                },
            )
            .with_text("−9: You get an emblem with \"Your opponents can't cast noncreature spells.\""),
        )
}
