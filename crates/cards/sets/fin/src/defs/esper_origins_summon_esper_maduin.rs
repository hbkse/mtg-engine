use crate::helpers::*;
use crate::ids::ESPER_ORIGINS_SUMMON_ESPER_MADUIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::object::CounterKind;

// Esper Origins: Surveil 2. You gain 2 life. If this spell was cast from a graveyard, exile it, then put it onto the battlefield transformed under its owner's control with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
// Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
// // Summon: Esper Maduin: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Reveal the top card of your library. If it's a permanent card, put it into your hand.
// II — Add {G}{G}.
// III — Other creatures you control get +2/+2 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let others = || creatures_you_control().other();
    let back = CardDefinition::saga(ESPER_ORIGINS_SUMMON_ESPER_MADUIN, "Summon: Esper Maduin", "")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Elemental"])
        .with_pt(4, 4)
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: permanent_card(mtg_engine_core::target::FilterZone::Library),
                        },
                        Effect::ReturnToHand(top()),
                    ),
                ]),
            )
            .with_text("I — Reveal the top card of your library. If it's a permanent card, put it into your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 2])),
            )
            .with_text("II — Add {G}{G}."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(others()),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    },
                    Effect::gain_keyword(Objects::Matching(others()), Keyword::Trample),
                ]),
            )
            .with_text("III — Other creatures you control get +2/+2 and gain trample until end of turn."),
        );
    CardDefinition::sorcery(ESPER_ORIGINS_SUMMON_ESPER_MADUIN, "Esper Origins", "{1}{G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Surveil(Amount::Fixed(2)),
                Effect::gain_life(2),
                Effect::when(
                    Condition::CastFromGraveyard,
                    Effect::seq(vec![
                        Effect::exile(Objects::This).named("exiled"),
                        Effect::put_onto_battlefield_transformed(
                            Objects::named("exiled"),
                            PlayerRef::OwnerOfThis,
                            Some((CounterKind::finality(), Amount::Fixed(1))),
                        ),
                    ]),
                ),
            ]),
        )
        .with_ability(Ability::flashback("{3}{G}"))
        .with_back_face(back)
}
