use crate::ids::ARCHANGEL_AVACYN_AVACYN_THE_PURIFIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Archangel Avacyn: Flash
// Flying, vigilance
// When Archangel Avacyn enters, creatures you control gain indestructible until end of turn.
// When a non-Angel creature you control dies, transform Archangel Avacyn at the beginning of the next upkeep.
// // Avacyn, the Purifier: Flying
// When this creature transforms into Avacyn, the Purifier, it deals 3 damage to each other creature and each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHANGEL_AVACYN_AVACYN_THE_PURIFIER,
        "Archangel Avacyn",
        "{3}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().you_control()),
                Keyword::Indestructible,
            ),
        )
        .with_text("When Archangel Avacyn enters, creatures you control gain indestructible until end of turn."),
    )
    .with_ability(
        // Rule 701.27g: the delayed trigger transforms her only if she
        // hasn't transformed since it was created.
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().not_subtype("Angel")),
            vec![],
            Effect::delayed(DelayedAt::NextUpkeep, Effect::Transform(Objects::This)),
        )
        .with_text("When a non-Angel creature you control dies, transform Archangel Avacyn at the beginning of the next upkeep."),
    )
    .with_back_face(
        CardDefinition::creature(
            ARCHANGEL_AVACYN_AVACYN_THE_PURIFIER,
            "Avacyn, the Purifier",
            "",
            &["Angel"],
            6,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature().other()),
                        DamageTo::Players(PlayerRef::EachOpponent),
                    ]),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("When this creature transforms into Avacyn, the Purifier, it deals 3 damage to each other creature and each opponent."),
        ),
    )
}
