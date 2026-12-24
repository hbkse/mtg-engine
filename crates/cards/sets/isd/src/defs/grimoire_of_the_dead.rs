use crate::helpers::*;
use crate::ids::GRIMOIRE_OF_THE_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Grimoire of the Dead: {1}, {T}, Discard a card: Put a study counter on Grimoire of the Dead.
// {T}, Remove three study counters from Grimoire of the Dead and sacrifice it: Put all creature cards from all graveyards onto the battlefield under your control. They're black Zombies in addition to their other colors and types.
pub fn card() -> CardDefinition {
    let study = || CounterKind::Named("study".into());
    CardDefinition::artifact(GRIMOIRE_OF_THE_DEAD, "Grimoire of the Dead", "{4}")
        .legendary()
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                put_counters(Objects::This, study(), 1),
            )
            .with_text("{1}, {T}, Discard a card: Put a study counter on Grimoire of the Dead."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::remove_counters_from(ObjectFilter::attached_self(), study(), 3),
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::seq(vec![
                    // Rule 611.2e: they're black Zombies as they enter.
                    Effect::EntersWith {
                        what: Objects::Matching(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .for_any_player(),
                        ),
                        changes: CharacteristicChanges {
                            add_colors: vec![Color::Black],
                            add_subtypes: strings(&["Zombie"]),
                            ..Default::default()
                        },
                    },
                    Effect::put_onto_battlefield(Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .for_any_player(),
                    )),
                ]),
            )
            .with_text("{T}, Remove three study counters from Grimoire of the Dead and sacrifice it: Put all creature cards from all graveyards onto the battlefield under your control. They're black Zombies in addition to their other colors and types."),
        )
}
