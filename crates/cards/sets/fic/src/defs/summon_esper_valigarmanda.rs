use crate::ids::SUMMON_ESPER_VALIGARMANDA;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Summon: Esper Valigarmanda: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Exile an instant or sorcery card from each graveyard.
// II, III, IV — Add {R} for each lore counter on this Saga. You may cast an instant or sorcery card exiled with this Saga, and mana of any type can be spent to cast that spell.
// Flying, haste
pub fn card() -> CardDefinition {
    let instant_or_sorcery = [CardType::Instant, CardType::Sorcery];
    CardDefinition::saga(
        SUMMON_ESPER_VALIGARMANDA,
        "Summon: Esper Valigarmanda",
        "{3}{R}",
    )
    .also_type(CardType::Creature)
    .with_subtypes(&["Saga", "Drake"])
    .with_pt(3, 3)
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                // You choose one in each graveyard, then all are exiled at
                // once.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_graveyard()
                            .any_type(&instant_or_sorcery)
                            .owned_by(ControllerFilter::ThatPlayer),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                // Rule 607.2a: for the other chapters.
                Effect::ExileWithSource(Objects::named("chosen")),
            ]),
        )
        .with_text("I — Exile an instant or sorcery card from each graveyard."),
    )
    .with_ability(
        Ability::chapter(
            &[2, 3, 4],
            vec![],
            Effect::seq(vec![
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Red],
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::lore()),
                    },
                }),
                // Rules 608.2g / 609.4b: cast while the ability resolves,
                // with mana of any type.
                Effect::CastIfAble {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .exiled_with_source()
                            .any_type(&instant_or_sorcery),
                    ),
                    player: PlayerRef::Controller,
                    free: false,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: true,
                    less: 0,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ]),
        )
        .with_text("II, III, IV — Add {R} for each lore counter on this Saga. You may cast an instant or sorcery card exiled with this Saga, and mana of any type can be spent to cast that spell."),
    )
}
