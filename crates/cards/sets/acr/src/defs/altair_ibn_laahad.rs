use crate::helpers::*;
use crate::ids::ALTAIR_IBN_LAAHAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Altaïr Ibn-La'Ahad: First strike
// Whenever Altaïr attacks, exile up to one target Assassin creature card from your graveyard with a memory counter on it. Then for each creature card you own in exile with a memory counter on it, create a tapped and attacking token that's a copy of it. Exile those tokens at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALTAIR_IBN_LAAHAD, "Altaïr Ibn-La'Ahad", "{R}{W}{B}", &["Human", "Assassin"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![
                    TargetSpec::object(creature_card_in_your_graveyard().subtype("Assassin"))
                        .optional(),
                ],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    put_counters(Objects::named("exiled"), named("memory"), 1),
                    // Every such card, this ability's or not.
                    Effect::CreateTokenCopies { attached_to: None,
                        of: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .with_type(CardType::Creature)
                                .you_own()
                                .with_counter(named("memory")),
                        ),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: true,
                    }
                    .named("created"),
                    // Rule 508.4: they enter attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    Effect::delayed(
                        DelayedAt::EndOfCombat,
                        Effect::exile(Objects::named("created")),
                    ),
                ]),
            )
            .with_text("Whenever Altaïr attacks, exile up to one target Assassin creature card from your graveyard with a memory counter on it. Then for each creature card you own in exile with a memory counter on it, create a tapped and attacking token that's a copy of it. Exile those tokens at end of combat."),
        )
}
