use crate::helpers::*;
use crate::ids::DOWSING_DAGGER_LOST_VALE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dowsing Dagger: When this Equipment enters, target opponent creates two 0/2 green Plant creature tokens with defender.
// Equipped creature gets +2/+1.
// Whenever equipped creature deals combat damage to a player, you may transform this Equipment.
// Equip {2}
// // Lost Vale: (Transforms from Dowsing Dagger.)
// {T}: Add three mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DOWSING_DAGGER_LOST_VALE, "Dowsing Dagger", "{2}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("xln", token_ids::PLANT_0_2_GREEN),
                    Amount::Fixed(2),
                ),
            )
            .with_text("When this Equipment enters, target opponent creates two 0/2 green Plant creature tokens with defender."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Transform(Objects::This)),
                },
            )
            .with_text("Whenever equipped creature deals combat damage to a player, you may transform this Equipment."),
        )
        .with_back_face(
            CardDefinition::land(DOWSING_DAGGER_LOST_VALE, "Lost Vale").with_ability(
                mana_ability(
                    vec![Cost::Tap],
                    Effect::produce(ManaProduce::Choice {
                        options: all_colors(),
                        count: 3,
                    }),
                ),
            ),
        )
}
