use crate::helpers::*;
use crate::ids::EIRDU_CARRIER_OF_DAWN_ISILU_CARRIER_OF_TWILIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Eirdu, Carrier of Dawn: Flying, lifelink
// Creature spells you cast have convoke. (Your creatures can help cast those spells. Each creature you tap while casting a creature spell pays for {1} or one mana of that creature's color.)
// At the beginning of your first main phase, you may pay {B}. If you do, transform Eirdu.
// // Isilu, Carrier of Twilight: Flying, lifelink
// Each other nontoken creature you control has persist. (When it dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
// At the beginning of your first main phase, you may pay {W}. If you do, transform Isilu.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIRDU_CARRIER_OF_DAWN_ISILU_CARRIER_OF_TWILIGHT,
        "Eirdu, Carrier of Dawn",
        "{3}{W}{W}",
        &["Elemental", "God"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    // Rule 610.5: each creature spell gains convoke as it's cast.
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        ability: Box::new(Ability::Keyword(Keyword::Convoke)),
    }))
    .with_ability(first_main_phase_transform(
        "{B}",
        "At the beginning of your first main phase, you may pay {B}. If you do, transform Eirdu.",
    ))
    .with_back_face(
        CardDefinition::creature(
            EIRDU_CARRIER_OF_DAWN_ISILU_CARRIER_OF_TWILIGHT,
            "Isilu, Carrier of Twilight",
            "",
            &["Elemental", "God"],
            5,
            5,
        )
        .legendary()
        .with_color_indicator(&[mtg_engine_core::mana::Color::Black])
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control().token(false).other(),
            ability: Box::new(Ability::persist()),
        }))
        .with_ability(first_main_phase_transform(
            "{W}",
            "At the beginning of your first main phase, you may pay {W}. If you do, transform Isilu.",
        )),
    )
}
