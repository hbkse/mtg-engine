use crate::helpers::*;
use crate::ids::WHIP_OF_EREBOS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Whip of Erebos: Creatures you control have lifelink.
// {2}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WHIP_OF_EREBOS, "Whip of Erebos", "{2}{B}{B}")
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Lifelink))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}{B}"), Cost::Tap],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::seq(vec![
                    Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                    // "It gains haste": no duration, so for as long as it stays.
                    Effect::Continuous {
                        what: Objects::named("entered"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::Haste,
                        ))),
                        until_end_of_turn: false,
                    },
                    // Rule 614.1a, for as long as it stays there.
                    Effect::exile_instead_of_leaving(Objects::named("entered")),
                    // Rule 603.7c: the permanent it returned, fixed as the delayed trigger is created.
                    at_next_end_step(Effect::exile(Objects::named("entered"))),
                ]),
            )
            .with_text("{2}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. Activate only as a sorcery.")
            .activate_only_as_sorcery(),
        )
}
