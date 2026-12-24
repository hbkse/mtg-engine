use crate::helpers::*;
use crate::ids::BIRGI_GOD_OF_STORYTELLING_HARNFEL_HORN_OF_BOUNTY;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, PlayUntil};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Birgi, God of Storytelling: Whenever you cast a spell, add {R}. Until end of turn, you don't lose this mana as steps and phases end.
// Creatures you control can boast twice during each of your turns rather than once.
// // Harnfel, Horn of Bounty: Discard a card: Exile the top two cards of your library. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIRGI_GOD_OF_STORYTELLING_HARNFEL_HORN_OF_BOUNTY,
        "Birgi, God of Storytelling",
        "{2}{R}",
        &["God"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 106.4: mana that persists until end of turn.
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![Red]),
                restriction: None,
                rider: None,
                persistent: true,
            },
        )
        .with_text("Whenever you cast a spell, add {R}. Until end of turn, you don't lose this mana as steps and phases end."),
    )
    // Rule 602.5b: an exception to "only once each turn".
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::YourTurn,
        ability: Box::new(StaticAbility::KeywordAbilitiesMoreTimesEachTurn {
            keyword: ActivatedKeyword::Boast,
            filter: ObjectFilter::creature().you_control(),
            times: 2,
        }),
    }))
    .with_modal_back_face(
        CardDefinition::artifact(
            BIRGI_GOD_OF_STORYTELLING_HARNFEL_HORN_OF_BOUNTY,
            "Harnfel, Horn of Bounty",
            "{4}{R}",
        )
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard],
                vec![],
                may_play_top(2, None, PlayUntil::EndOfTurn),
            )
            .with_text("Discard a card: Exile the top two cards of your library. You may play those cards this turn."),
        ),
    )
}
