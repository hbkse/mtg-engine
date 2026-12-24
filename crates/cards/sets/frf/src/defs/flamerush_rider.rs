use crate::ids::FLAMERUSH_RIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Flamerush Rider: Whenever this creature attacks, create a token that's a copy of another target attacking creature and that's tapped and attacking. Exile the token at end of combat.
// Dash {2}{R}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAMERUSH_RIDER, "Flamerush Rider", "{4}{R}", &["Human", "Warrior"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
                Effect::seq(vec![
                    // Rules 110.5b, 508.4: tapped and attacking, never declared.
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: CopyExceptions::default(),
                        tapped: true,
}.named("created"),
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    // Rule 603.7c: the token the previous instructions made.
                    Effect::delayed(DelayedAt::EndOfCombat, Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("Whenever this creature attacks, create a token that's a copy of another target attacking creature and that's tapped and attacking. Exile the token at end of combat."),
        )
        .dash("{2}{R}{R}")
}
