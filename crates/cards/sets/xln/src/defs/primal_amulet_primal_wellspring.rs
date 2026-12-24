use crate::helpers::*;
use crate::ids::PRIMAL_AMULET_PRIMAL_WELLSPRING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaRider;

// Primal Amulet: Instant and sorcery spells you cast cost {1} less to cast.
// Whenever you cast an instant or sorcery spell, put a charge counter on this artifact. Then if there are four or more charge counters on it, you may remove those counters and transform it.
// // Primal Wellspring: (Transforms from Primal Amulet.)
// {T}: Add one mana of any color. When that mana is spent to cast an instant or sorcery spell, copy that spell and you may choose new targets for the copy.
pub fn card() -> CardDefinition {
    let charge = || named("charge");
    let charges = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(charge()),
    };
    CardDefinition::artifact(
        PRIMAL_AMULET_PRIMAL_WELLSPRING,
        "Primal Amulet",
        "{4}",
    )
    .with_ability(Ability::Static(StaticAbility::cost_reduction_mana(
        instant_or_sorcery_spell(),
        "{1}",
    )))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, charge(), 1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: charges(),
                        n: 4,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: charge(),
                                count: charges(),
                            },
                            Effect::Transform(Objects::This),
                        ])),
                    },
                ),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, put a charge counter on this artifact. Then if there are four or more charge counters on it, you may remove those counters and transform it."),
    )
    .with_back_face(
        CardDefinition::land(PRIMAL_AMULET_PRIMAL_WELLSPRING, "Primal Wellspring").with_ability(
            tap_mana_ability(Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                },
                restriction: None,
                rider: Some(ManaRider::CopySpell {
                    spells: instant_or_sorcery_spell(),
                }),
                persistent: false,
            }),
        ),
    )
}
