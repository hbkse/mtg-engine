use crate::ids::CIRCU_DIMIR_LOBOTOMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Circu, Dimir Lobotomist: Whenever you cast a blue spell, exile the top card of target player's library.
// Whenever you cast a black spell, exile the top card of target player's library.
// Your opponents can't cast spells with the same name as a card exiled with Circu.
pub fn card() -> CardDefinition {
    let exile_top = || {
        Effect::ExileWithSource(Objects::TopOfLibrary {
            of: PlayerRef::Target(0),
            count: Box::new(Amount::Fixed(1)),
        })
    };
    CardDefinition::creature(
        CIRCU_DIMIR_LOBOTOMIST,
        "Circu, Dimir Lobotomist",
        "{2}{U}{B}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Blue)),
            vec![TargetSpec::player()],
            exile_top(),
        )
        .with_text(
            "Whenever you cast a blue spell, exile the top card of target player's library.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Black)),
            vec![TargetSpec::player()],
            exile_top(),
        )
        .with_text(
            "Whenever you cast a black spell, exile the top card of target player's library.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().shares(
            SharedQuality::Name,
            ObjectFilter::card_in_exile().exiled_with_source(),
        ),
        casters: Who::Opponent,
    }))
}
