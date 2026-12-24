use crate::helpers::*;
use crate::ids::GRIM_REAPERS_SCYTHE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Grim Reaper's Scythe: Whenever one or more creature cards leave your graveyard, create a 2/2 black Zombie creature token.
// {3}{B}, {T}, Sacrifice two creatures: Return target creature card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRIM_REAPERS_SCYTHE, "Grim Reaper's Scythe", "{2}{B}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    card_leaves_your_graveyard().object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .you_own()
                            .with_type(CardType::Creature),
                    ),
                ),
                vec![],
                Effect::create_tokens(token("msc", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("Whenever one or more creature cards leave your graveyard, create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{3}{B}"),
                    Cost::Tap,
                    Cost::sacrifice_permanents(ObjectFilter::creature(), 2, vec![]),
                ],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::put_onto_battlefield(Objects::Target(0))
                    .with_entry_counters(CounterKind::finality(), Amount::Fixed(1)),
            )
            .with_text("{3}{B}, {T}, Sacrifice two creatures: Return target creature card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery."),
        )
}
