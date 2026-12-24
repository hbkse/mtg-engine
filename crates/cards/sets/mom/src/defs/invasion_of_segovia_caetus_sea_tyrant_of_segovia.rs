use crate::helpers::*;
use crate::ids::INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Invasion of Segovia: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, create two 1/1 blue Kraken creature tokens with trample.
// // Caetus, Sea Tyrant of Segovia: Noncreature spells you cast have convoke. (Your creatures can help cast those spells. Each creature you tap while casting a noncreature spell pays for {1} or one mana of that creature's color.)
// At the beginning of your end step, untap up to four target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA,
        "Invasion of Segovia",
        "{2}{U}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mom", token_ids::KRAKEN_1_1_BLUE),
            2,
        ))
        .with_text(
            "When this Siege enters, create two 1/1 blue Kraken creature tokens with trample.",
        ),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA,
            "Caetus, Sea Tyrant of Segovia",
            "",
            &["Serpent"],
            3,
            3,
        )
        .legendary()
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: noncreature_spell(),
            ability: Box::new(Ability::Keyword(Keyword::Convoke)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::creature().up_to(Amount::Fixed(4))],
                Effect::Untap(Objects::EachTarget),
            )
            .with_text("At the beginning of your end step, untap up to four target creatures."),
        ),
    )
}
