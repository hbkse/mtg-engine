use crate::helpers::*;
use crate::ids::MOUNT_DOOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Mount Doom: {T}, Pay 1 life: Add {B} or {R}.
// {1}{B}{R}, {T}: Mount Doom deals 1 damage to each opponent.
// {5}{B}{R}, {T}, Sacrifice Mount Doom and a legendary artifact: Choose up to two creatures, then destroy the rest. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(MOUNT_DOOM, "Mount Doom")
        .legendary()
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Black, ManaType::Red],
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{R}"), Cost::Tap],
                vec![],
                damage_each_opponent(1),
            )
            .with_text("{1}{B}{R}, {T}: Mount Doom deals 1 damage to each opponent."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{5}{B}{R}"),
                    Cost::Tap,
                    Cost::SacrificeThis,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .supertype(Supertype::Legendary)
                            .you_control(),
                    ),
                ],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(2),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature().other_than(Objects::named("chosen")),
                    )),
                ]),
            )
            .with_text("{5}{B}{R}, {T}, Sacrifice Mount Doom and a legendary artifact: Choose up to two creatures, then destroy the rest. Activate only as a sorcery."),
        )
}
