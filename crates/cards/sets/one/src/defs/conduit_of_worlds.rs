use crate::helpers::*;
use crate::ids::CONDUIT_OF_WORLDS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Conduit of Worlds: You may play lands from your graveyard.
// {T}: Choose target nonland permanent card in your graveyard. If you haven't cast a spell this turn, you may cast that card. If you do, you can't cast additional spells this turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONDUIT_OF_WORLDS, "Conduit of Worlds", "{2}{G}{G}")
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_graveyard().you_control().with_type(Land),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(
            activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    nonland_permanent_card_in_your_graveyard(),
                )],
                Effect::when(
                    Condition::Not(Box::new(Condition::happened_this_turn(
                        EventFilter::cast(Who::You, ObjectFilter::spell()),
                    ))),
                    Effect::seq(vec![
                        Effect::CastIfAble {
less: 0,
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            free: false,
                            optional: true,
                            exiled_instead_of_graveyard: false,
                            cost: None,
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                        }.named("cast"),
                        // "If you do": it was cast.
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("cast"),
                                n: 1,
                            },
                            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantCast {
                                    spells: ObjectFilter::spell(),
                                    casters: Who::You,
                                })]),
                        ),
                    ]),
                ),
                true,
                false,
                None,
            )
            .with_text("{T}: Choose target nonland permanent card in your graveyard. If you haven't cast a spell this turn, you may cast that card. If you do, you can't cast additional spells this turn. Activate only as a sorcery."),
        )
}
