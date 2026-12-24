use crate::ids::SHACKLES_OF_TREACHERY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shackles of Treachery: Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and "Whenever this creature deals damage, destroy target Equipment attached to it."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHACKLES_OF_TREACHERY, "Shackles of Treachery", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::GainAbility(Box::new(
                    Ability::triggered(
                        Trigger::deals_damage(
                            ObjectFilter::attached_self(),
                            None,
                            DamageRecipient::Anything,
                        ),
                        vec![TargetSpec::object(
                            ObjectFilter::permanent()
                                .subtype("Equipment")
                                .attached_to_this(),
                        )],
                        Effect::Destroy(Objects::Target(0)),
                    )
                    .with_text("Whenever this creature deals damage, destroy target Equipment attached to it."),
                )),
                until_end_of_turn: true,
            },
        ]),
    )
}
